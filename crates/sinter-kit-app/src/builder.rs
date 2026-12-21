//! Constructor fluido estilo Laravel para ensamblar una [`SinterApp`].

use crate::binding::ParamHook;
use crate::error::AppError;
use crate::kernel::SinterApp;
use crate::provider::{BuildContext, Provider};
use sinter_kit_engine::EngineHost;
use sinter_kit_logic::{History, MidiLearn, Project};
use sinter_kit_synth_api::SynthEngine;
use std::collections::BTreeMap;

/// Ensambla providers, dispositivos DSP y hooks de parámetros en un núcleo
/// headless listo para cualquier host o renderer.
pub struct AppBuilder {
    name: String,
    providers: Vec<Box<dyn Provider>>,
    devices: Vec<(String, Box<dyn SynthEngine>)>,
    param_hooks: Vec<(String, f32, Option<ParamHook>)>,
}

impl AppBuilder {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            providers: Vec::new(),
            devices: Vec::new(),
            param_hooks: Vec::new(),
        }
    }

    /// Instala un Service Provider (`AudioEngineProvider`, `TransportProvider`…).
    #[must_use]
    pub fn with<P: Provider + 'static>(mut self, provider: P) -> Self {
        self.providers.push(Box::new(provider));
        self
    }

    /// Registra un instrumento o efecto bajo una clave estable de catálogo.
    #[must_use]
    pub fn register_device(mut self, key: impl Into<String>, engine: Box<dyn SynthEngine>) -> Self {
        self.devices.push((key.into(), engine));
        self
    }

    /// Enlaza explícitamente un parámetro con un valor por defecto y un hook.
    #[must_use]
    pub fn bind_param(
        mut self,
        id: impl Into<String>,
        default: f32,
        hook: impl FnMut(f32) + Send + 'static,
    ) -> Self {
        self.param_hooks
            .push((id.into(), default, Some(Box::new(hook))));
        self
    }

    /// Construye y prepara la aplicación lista para procesar audio y eventos.
    pub fn build(self) -> Result<SinterApp, AppError> {
        let mut ctx = BuildContext::new();
        for provider in &self.providers {
            provider.register(&mut ctx)?;
        }
        for (id, default, hook) in self.param_hooks {
            ctx.params.register(id, default, hook);
        }

        let mut engine = EngineHost::new();
        let mut device_ids = BTreeMap::new();
        for (key, dev) in self.devices {
            let id = engine.register(dev);
            device_ids.insert(key, id);
        }
        engine.prepare(ctx.sample_rate, ctx.max_block_size);

        let transport = ctx.transport.unwrap_or_default();
        let mut project = Project::new(&self.name);
        project.tempo = transport.tempo;

        Ok(SinterApp::from_parts(
            self.name,
            ctx.capabilities,
            engine,
            device_ids,
            project,
            History::default(),
            transport,
            MidiLearn::default(),
            ctx.midi_learn_enabled,
            ctx.persistence_schema,
            ctx.params,
            ctx.panel,
        ))
    }
}
