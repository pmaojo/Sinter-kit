//! Service Providers del framework Sinter Kit.
//!
//! Cada capacidad (motor de audio, transporte, MIDI, persistencia, panel UI)
//! se enchufa al `AppBuilder` como un `Provider` independiente. El kernel
//! cablea sus canales y estado durante `build()`.

use crate::binding::ParamRegistry;
use crate::error::AppError;
use sinter_kit_logic::{Tempo, Transport};
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::PanelController;

/// Estado acumulado durante la fase de registro de providers.
pub struct BuildContext {
    pub(crate) sample_rate: f32,
    pub(crate) max_block_size: usize,
    pub(crate) capabilities: Vec<&'static str>,
    pub(crate) transport: Option<Transport>,
    pub(crate) midi_learn_enabled: bool,
    pub(crate) persistence_schema: Option<u32>,
    pub(crate) panel: Option<PanelController>,
    pub(crate) params: ParamRegistry,
}

impl BuildContext {
    pub(crate) fn new() -> Self {
        Self {
            sample_rate: 48_000.0,
            max_block_size: 512,
            capabilities: Vec::new(),
            transport: None,
            midi_learn_enabled: false,
            persistence_schema: None,
            panel: None,
            params: ParamRegistry::new(),
        }
    }

    /// Declara una capacidad instalada (evitando duplicados).
    pub fn enable_capability(&mut self, name: &'static str) {
        if !self.capabilities.contains(&name) {
            self.capabilities.push(name);
        }
    }

    /// Acceso al registro de parámetros durante la fase de construcción.
    pub fn params_mut(&mut self) -> &mut ParamRegistry {
        &mut self.params
    }
}

/// Contrato de Service Provider estilo Laravel para Sinter Kit.
pub trait Provider {
    /// Identificador único de la capacidad.
    fn name(&self) -> &'static str;

    /// Registra configuración, bindings o recursos en el contexto.
    fn register(&self, ctx: &mut BuildContext) -> Result<(), AppError>;
}

/// Configura el motor de audio (`EngineHost`) con sample rate y bloque máximo.
#[derive(Debug, Clone, Copy)]
pub struct AudioEngineProvider {
    pub sample_rate: f32,
    pub max_block_size: usize,
}

impl Default for AudioEngineProvider {
    fn default() -> Self {
        Self {
            sample_rate: 48_000.0,
            max_block_size: 512,
        }
    }
}

impl AudioEngineProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn sample_rate(mut self, hz: f32) -> Self {
        self.sample_rate = hz.max(8_000.0);
        self
    }

    #[must_use]
    pub fn max_block_size(mut self, frames: usize) -> Self {
        self.max_block_size = frames.max(32);
        self
    }
}

impl Provider for AudioEngineProvider {
    fn name(&self) -> &'static str {
        "audio-engine"
    }

    fn register(&self, ctx: &mut BuildContext) -> Result<(), AppError> {
        ctx.sample_rate = self.sample_rate;
        ctx.max_block_size = self.max_block_size;
        ctx.enable_capability(self.name());
        Ok(())
    }
}

/// Instala transporte musical (play/stop/record, tempo, compás).
#[derive(Debug, Clone, Copy)]
pub struct TransportProvider {
    pub bpm: f64,
}

impl Default for TransportProvider {
    fn default() -> Self {
        Self { bpm: 120.0 }
    }
}

impl TransportProvider {
    #[must_use]
    pub fn bpm(mut self, bpm: f64) -> Self {
        self.bpm = bpm;
        self
    }
}

impl Provider for TransportProvider {
    fn name(&self) -> &'static str {
        "transport"
    }

    fn register(&self, ctx: &mut BuildContext) -> Result<(), AppError> {
        ctx.transport = Some(Transport::new(Tempo::new(self.bpm)));
        ctx.enable_capability(self.name());
        Ok(())
    }
}

/// Habilita enrutado MIDI y MIDI Learn.
#[derive(Debug, Clone, Copy, Default)]
pub struct MidiProvider {
    pub learn: bool,
}

impl MidiProvider {
    #[must_use]
    pub fn with_learn(mut self) -> Self {
        self.learn = true;
        self
    }
}

impl Provider for MidiProvider {
    fn name(&self) -> &'static str {
        "midi"
    }

    fn register(&self, ctx: &mut BuildContext) -> Result<(), AppError> {
        ctx.midi_learn_enabled = self.learn;
        ctx.enable_capability(self.name());
        Ok(())
    }
}

/// Habilita persistencia versionada de proyectos (JSON/YAML).
#[derive(Debug, Clone, Copy)]
pub struct PersistenceProvider {
    pub schema: u32,
}

impl PersistenceProvider {
    #[must_use]
    pub fn versioned(schema: u32) -> Self {
        Self { schema }
    }
}

impl Default for PersistenceProvider {
    fn default() -> Self {
        Self { schema: 1 }
    }
}

impl Provider for PersistenceProvider {
    fn name(&self) -> &'static str {
        "persistence"
    }

    fn register(&self, ctx: &mut BuildContext) -> Result<(), AppError> {
        ctx.persistence_schema = Some(self.schema);
        ctx.enable_capability(self.name());
        Ok(())
    }
}

/// Carga `panel.yaml` y `theme.yaml` y auto-registra todos los `binding`
/// declarados en el panel dentro del `ParamRegistry` del kernel.
#[derive(Debug, Clone)]
pub struct UiBindingProvider {
    panel_yaml: String,
    theme_yaml: Option<String>,
}

impl UiBindingProvider {
    #[must_use]
    pub fn from_yaml(panel_yaml: impl Into<String>, theme_yaml: Option<String>) -> Self {
        Self {
            panel_yaml: panel_yaml.into(),
            theme_yaml,
        }
    }
}

impl Provider for UiBindingProvider {
    fn name(&self) -> &'static str {
        "ui-binding"
    }

    fn register(&self, ctx: &mut BuildContext) -> Result<(), AppError> {
        let (panel, theme) =
            load_panel(&self.panel_yaml, self.theme_yaml.as_deref()).map_err(AppError::Config)?;
        for comp in panel.rows.iter().flatten() {
            if let Some(binding) = &comp.binding {
                ctx.params.register(binding.clone(), comp.value, None);
            }
        }
        ctx.panel = Some(PanelController::new(panel, theme));
        ctx.enable_capability(self.name());
        Ok(())
    }
}
