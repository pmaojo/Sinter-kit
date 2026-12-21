//! Aislamiento (*sandbox*) para plugins de terceros en la ruta de audio.
//!
//! Contrato de fallo seguro (igual que `rackai-plugin-host`):
//! - Si un **efecto** falla o entra en estado degradado, deja pasar la
//!   señal *dry* sin alterar y sin bloquear el hilo de audio.
//! - Si un **instrumento** falla, emite silencio limpio sin propagar NaN
//!   ni derribar el callback.
//! - Declara `latency_samples()` para que el mezclador aplique PDC.

use crate::types::{HostedPlugin, PluginCategory, PluginDescriptor, PluginParamInfo};
use sinter_kit_engine::AudioEffect;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Configuración del sandbox de audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SandboxConfig {
    /// Latencia adicional compensada del puente sandbox (p. ej. 1024 muestras).
    pub bridge_latency_samples: usize,
    /// Si es `true`, captura pánicos/errores y conmuta a modo seguro.
    pub isolate_faults: bool,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            bridge_latency_samples: 1024,
            isolate_faults: true,
        }
    }
}

/// Estado de salud del plugin aislado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxState {
    Healthy,
    Faulted,
}

/// Envoltorio con aislamiento de fallos y buffers preasignados en `prepare`.
pub struct SandboxedPlugin {
    inner: Box<dyn HostedPlugin>,
    config: SandboxConfig,
    state: SandboxState,
    last_error: Option<String>,
    /// Copias *dry* preasignadas para rollback instantáneo de efectos sin asignar en RT.
    dry_l: Vec<f32>,
    dry_r: Vec<f32>,
}

impl SandboxedPlugin {
    #[must_use]
    pub fn new(inner: Box<dyn HostedPlugin>, config: SandboxConfig) -> Self {
        Self {
            inner,
            config,
            state: SandboxState::Healthy,
            last_error: None,
            dry_l: Vec::new(),
            dry_r: Vec::new(),
        }
    }

    #[must_use]
    pub fn state(&self) -> SandboxState {
        self.state
    }

    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    #[must_use]
    pub fn descriptor(&self) -> &PluginDescriptor {
        self.inner.descriptor()
    }

    #[must_use]
    pub fn params(&self) -> &[PluginParamInfo] {
        self.inner.params()
    }

    pub fn set_param(&mut self, id: u32, value: f32) {
        if self.state == SandboxState::Healthy {
            self.inner.set_param(id, value);
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        if self.state == SandboxState::Healthy {
            self.inner.note_on(note, velocity);
        }
    }

    pub fn note_off(&mut self, note: u8) {
        if self.state == SandboxState::Healthy {
            self.inner.note_off(note);
        }
    }

    /// Preasigna buffers *dry* y prepara el plugin interno.
    pub fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        self.dry_l.resize(max_block_size, 0.0);
        self.dry_r.resize(max_block_size, 0.0);
        self.inner.prepare(sample_rate, max_block_size);
    }

    /// Latencia total reportada al mezclador (interna + puente sandbox).
    #[must_use]
    pub fn latency_samples(&self) -> usize {
        let bridge = if self.config.isolate_faults {
            self.config.bridge_latency_samples
        } else {
            0
        };
        self.inner.latency_samples() + bridge
    }

    /// Procesa un bloque estéreo aplicando política de fallo seguro sin
    /// asignar en el camino sano.
    pub fn process_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let is_effect = self.inner.descriptor().category == PluginCategory::Effect;

        if self.state != SandboxState::Healthy {
            if !is_effect {
                left[..n].fill(0.0);
                right[..n].fill(0.0);
            }
            return;
        }

        if is_effect && n <= self.dry_l.len() {
            self.dry_l[..n].copy_from_slice(&left[..n]);
            self.dry_r[..n].copy_from_slice(&right[..n]);
        }

        let res = if self.config.isolate_faults {
            match catch_unwind(AssertUnwindSafe(|| {
                self.inner.process_audio(&mut left[..n], &mut right[..n])
            })) {
                Ok(r) => r,
                Err(_) => Err("pánico en plugin".into()),
            }
        } else {
            self.inner.process_audio(&mut left[..n], &mut right[..n])
        };

        if let Err(err) = res {
            self.state = SandboxState::Faulted;
            self.last_error = Some(err);
            if is_effect && n <= self.dry_l.len() {
                left[..n].copy_from_slice(&self.dry_l[..n]);
                right[..n].copy_from_slice(&self.dry_r[..n]);
            } else if !is_effect {
                left[..n].fill(0.0);
                right[..n].fill(0.0);
            }
            return;
        }

        // Defensa contra NaN/Inf saliendo de plugins de terceros.
        for s in left[..n].iter_mut().chain(right[..n].iter_mut()) {
            if !s.is_finite() {
                *s = 0.0;
            }
        }
    }
}

impl AudioEffect for SandboxedPlugin {
    fn name(&self) -> &str {
        &self.inner.descriptor().name
    }

    fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        SandboxedPlugin::prepare(self, sample_rate, max_block_size);
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], _sample_rate: f32) {
        SandboxedPlugin::process_block(self, left, right);
    }

    fn latency_samples(&self) -> usize {
        SandboxedPlugin::latency_samples(self)
    }

    fn reset(&mut self) {
        self.inner.reset();
    }
}
