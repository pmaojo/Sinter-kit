//! Registro y orquestador de plugins ([`PluginHost`]) + Service Provider
//! ([`PluginHostProvider`]) para enchufar hosting CLAP/VST3 a `SinterApp`.

use crate::preflight::{run_preflight, FileExistsProbe, PreflightProbe};
use crate::quarantine::Quarantine;
use crate::sandbox::{SandboxConfig, SandboxedPlugin};
use crate::types::{PluginBackend, PluginDescriptor, PluginError, PluginFormat};
use sinter_kit_app::{AppError, BuildContext, Provider};
use std::collections::BTreeMap;
use std::path::Path;

/// Orquestador de escaneo, preflight, cuarentena e instanciación en sandbox.
pub struct PluginHost {
    backends: Vec<Box<dyn PluginBackend>>,
    catalog: BTreeMap<String, PluginDescriptor>,
    quarantine: Quarantine,
    probe: Box<dyn PreflightProbe>,
    sandbox_config: SandboxConfig,
}

impl Default for PluginHost {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginHost {
    #[must_use]
    pub fn new() -> Self {
        Self {
            backends: Vec::new(),
            catalog: BTreeMap::new(),
            quarantine: Quarantine::new(),
            probe: Box::new(FileExistsProbe),
            sandbox_config: SandboxConfig::default(),
        }
    }

    pub fn register_backend(&mut self, backend: impl PluginBackend + 'static) {
        self.backends.push(Box::new(backend));
    }

    pub fn set_probe(&mut self, probe: impl PreflightProbe + 'static) {
        self.probe = Box::new(probe);
    }

    pub fn set_sandbox_config(&mut self, config: SandboxConfig) {
        self.sandbox_config = config;
    }

    pub fn quarantine(&self) -> &Quarantine {
        &self.quarantine
    }

    pub fn quarantine_mut(&mut self) -> &mut Quarantine {
        &mut self.quarantine
    }

    #[must_use]
    pub fn catalog(&self) -> Vec<&PluginDescriptor> {
        self.catalog.values().collect()
    }

    /// Escanea `path` con el backend registrado para `format` y añade los
    /// descriptores descubiertos al catálogo.
    pub fn scan_path(
        &mut self,
        format: PluginFormat,
        path: &Path,
    ) -> Result<Vec<PluginDescriptor>, PluginError> {
        let backend = self
            .backends
            .iter()
            .find(|b| b.format() == format)
            .ok_or(PluginError::BackendMissing(format))?;
        let found = backend.scan(path)?;
        for desc in &found {
            self.catalog.insert(desc.id.clone(), desc.clone());
        }
        Ok(found)
    }

    /// Ejecuta `preflight` (respetando cuarentena) e instancia el plugin
    /// envuelto en [`SandboxedPlugin`].
    pub fn instantiate(&mut self, plugin_id: &str) -> Result<SandboxedPlugin, PluginError> {
        let desc = self
            .catalog
            .get(plugin_id)
            .cloned()
            .ok_or_else(|| PluginError::NotFound(plugin_id.to_string()))?;

        run_preflight(self.probe.as_ref(), &desc, &mut self.quarantine)?;

        let backend = self
            .backends
            .iter()
            .find(|b| b.format() == desc.format)
            .ok_or(PluginError::BackendMissing(desc.format))?;

        let inner = backend.instantiate(&desc).inspect_err(|err| {
            self.quarantine.record_failure(&desc.path, err.to_string());
        })?;
        Ok(SandboxedPlugin::new(inner, self.sandbox_config))
    }
}

/// Service Provider para declarar hosting de plugins en `AppBuilder`.
#[derive(Debug, Clone, Copy)]
pub struct PluginHostProvider {
    pub sandbox: SandboxConfig,
}

impl Default for PluginHostProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginHostProvider {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sandbox: SandboxConfig::default(),
        }
    }

    #[must_use]
    pub fn sandbox(mut self, enabled: bool) -> Self {
        self.sandbox.isolate_faults = enabled;
        self
    }

    #[must_use]
    pub fn bridge_latency(mut self, samples: usize) -> Self {
        self.sandbox.bridge_latency_samples = samples;
        self
    }
}

impl Provider for PluginHostProvider {
    fn name(&self) -> &'static str {
        "plugin-host"
    }

    fn register(&self, ctx: &mut BuildContext) -> Result<(), AppError> {
        ctx.enable_capability(self.name());
        Ok(())
    }
}
