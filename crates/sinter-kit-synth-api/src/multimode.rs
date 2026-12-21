//! Un instrumento con varias caras: [`MultiMode`] compone N motores ya hechos tras un selector
//! de modo, y solo el activo suena.
//!
//! # Disposición de parámetros
//!
//! `[Mode, bloque 0, bloque 1, ...]`. Cada bloque son los parámetros de su núcleo tal cual,
//! desplazados por [`MultiMode::mode_offset`]. Es estable: cambiar de modo no reindexa nada,
//! así que la automatización y los proyectos guardados siguen apuntando al mismo mando y cada
//! cara conserva su parche al volver a ella.
//!
//! # Tiempo real
//!
//! Los eventos no interceptados (`ControlChange`, `PitchBend`, `ProgramChange`, `Custom`) se
//! reenvían al núcleo activo por un búfer preasignado; si desborda se vacía con un bloque de
//! longitud cero, así que nunca se pierde un evento ni se asigna en el hilo de audio. Cambiar
//! de modo silencia el saliente.

/// Pruebas de paridad compartidas por todos los instrumentos compuestos con [`MultiMode`].
pub mod testing;
mod traits;

use crate::{
    EngineEvent, EngineEventKind, EngineId, ParamDescriptor, Parameterized, PresetBank,
    SynthEngine, VoiceMeter,
};
use std::sync::Arc;

/// Capacidad del búfer de eventos reenviados al núcleo activo.
const FORWARD_CAPACITY: usize = 64;

/// Núcleo componible dentro de [`MultiMode`]: cualquier `SynthEngine` con
/// parámetros y banco de presets (puede ser vacío).
pub trait ModeCore: SynthEngine + PresetBank {}

impl<T: SynthEngine + PresetBank> ModeCore for T {}

/// Selector de modo sobre N motores [`ModeCore`].
pub struct MultiMode {
    name: &'static str,
    target_id: EngineId,
    mode_names: &'static [&'static str],
    pub(super) mode: usize,
    pub(super) cores: Vec<Box<dyn ModeCore>>,
    pub(super) params: Vec<ParamDescriptor>,
    offsets: Vec<usize>,
    forward: Vec<EngineEvent>,
    pub(super) presets: Vec<(usize, usize)>,
    pub(super) categories: Vec<String>,
    pub(super) defaults: Vec<f32>,
}

impl std::fmt::Debug for MultiMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MultiMode")
            .field("name", &self.name)
            .field("mode", &self.mode_name(self.mode))
            .finish_non_exhaustive()
    }
}

impl MultiMode {
    /// Construye un instrumento multimodo donde `cores[i]` es la cara `mode_names[i]`.
    ///
    /// # Panics
    /// Si no hay caras o difiere el número de nombres y núcleos.
    #[must_use]
    pub fn new(
        name: &'static str,
        target_id: EngineId,
        mode_names: &'static [&'static str],
        cores: Vec<Box<dyn ModeCore>>,
    ) -> Self {
        assert!(!cores.is_empty() && cores.len() == mode_names.len());
        let mut params = vec![ParamDescriptor::with_range(
            "Mode",
            0.0,
            (cores.len() - 1) as f32,
            0.0,
            "",
        )];
        let mut offsets = Vec::with_capacity(cores.len());
        let mut presets = Vec::new();
        let mut categories = Vec::new();
        for (mode, core) in cores.iter().enumerate() {
            offsets.push(params.len());
            params.extend_from_slice(core.params());
            for local in 0..core.preset_count() {
                presets.push((mode, local));
                categories.push(format!(
                    "{} · {}",
                    mode_names[mode],
                    core.preset_category(local)
                ));
            }
        }
        let mut engine = Self {
            name,
            target_id,
            mode_names,
            mode: 0,
            cores,
            params,
            offsets,
            forward: Vec::with_capacity(FORWARD_CAPACITY),
            presets,
            categories,
            defaults: Vec::new(),
        };
        engine.defaults = (0..engine.params.len())
            .map(|i| engine.get_param(i as u16))
            .collect();
        engine
    }

    /// Cara activa actual.
    #[must_use]
    pub const fn mode(&self) -> usize {
        self.mode
    }

    /// Número total de caras.
    #[must_use]
    pub fn mode_count(&self) -> usize {
        self.cores.len()
    }

    /// Nombre de la cara `mode` (`""` si no existe).
    #[must_use]
    pub fn mode_name(&self, mode: usize) -> &'static str {
        self.mode_names.get(mode).copied().unwrap_or("")
    }

    /// Identificador de destino (`EngineId`) que atiende este instrumento.
    #[must_use]
    pub const fn target_id(&self) -> EngineId {
        self.target_id
    }

    /// Primer índice del bloque de parámetros de `mode` dentro de `params()`.
    #[must_use]
    pub fn mode_offset(&self, mode: usize) -> usize {
        self.offsets[mode]
    }

    /// Acceso mutable al núcleo de la cara `mode` (fuera del hilo RT).
    pub fn core_mut(&mut self, mode: usize) -> Option<&mut dyn ModeCore> {
        Some(self.cores.get_mut(mode)?.as_mut())
    }

    /// Descriptores de parámetros locales de la cara `mode`.
    #[must_use]
    pub fn mode_params(&self, mode: usize) -> &[ParamDescriptor] {
        self.cores[mode].params()
    }

    /// Cambia de cara y silencia la saliente para no dejar voces colgadas.
    pub fn set_mode(&mut self, mode: usize) {
        let mode = mode.min(self.cores.len() - 1);
        if mode != self.mode {
            self.cores[self.mode].reset();
            self.mode = mode;
        }
    }

    pub(super) fn locate(&self, idx: usize) -> Option<(usize, u16)> {
        let mode = self.offsets.iter().rposition(|&o| idx >= o)?;
        let local = idx - self.offsets[mode];
        (local < self.cores[mode].params().len()).then_some((mode, local as u16))
    }

    fn flush_forward(&mut self, sample_rate: f32) {
        if self.forward.is_empty() {
            return;
        }
        self.cores[self.mode].process_block(&mut [], &mut [], &self.forward, sample_rate);
        self.forward.clear();
    }
}

impl SynthEngine for MultiMode {
    fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        for core in &mut self.cores {
            core.prepare(sample_rate, max_block_size);
        }
    }

    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        sample_rate: f32,
    ) {
        for ev in events {
            if ev.target != self.target_id && ev.target != EngineId::BROADCAST {
                continue;
            }
            match ev.kind {
                EngineEventKind::NoteOn { note, velocity } => {
                    self.cores[self.mode].note_on(note, velocity);
                }
                EngineEventKind::NoteOff { note } => {
                    self.cores[self.mode].note_off(note);
                }
                EngineEventKind::ParamChange { index, value } => {
                    self.set_param(index, value);
                }
                EngineEventKind::ControlChange { .. }
                | EngineEventKind::PitchBend { .. }
                | EngineEventKind::ProgramChange { .. }
                | EngineEventKind::Custom { .. } => {
                    if self.forward.len() == FORWARD_CAPACITY {
                        self.flush_forward(sample_rate);
                    }
                    self.forward.push(*ev);
                }
            }
        }
        self.flush_forward(sample_rate);
        self.cores[self.mode].process_block(output_l, output_r, &[], sample_rate);
    }

    fn note_on(&mut self, note: u8, velocity: f32) {
        self.cores[self.mode].note_on(note, velocity);
    }

    fn note_off(&mut self, note: u8) {
        self.cores[self.mode].note_off(note);
    }

    fn reset(&mut self) {
        for core in &mut self.cores {
            core.reset();
        }
    }

    fn active_voice_count(&self) -> usize {
        self.cores[self.mode].active_voice_count()
    }

    fn voice_meter(&self) -> Option<Arc<VoiceMeter>> {
        self.cores[self.mode].voice_meter()
    }

    fn latency_samples(&self) -> usize {
        self.cores[self.mode].latency_samples()
    }

    fn name(&self) -> &str {
        self.name
    }
}
