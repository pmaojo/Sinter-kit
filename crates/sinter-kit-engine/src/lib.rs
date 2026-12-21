//! Motor fino con registro abierto de instrumentos.
//!
//! No conoce ningún instrumento concreto: el host registra motores
//! `Box<dyn SynthEngine>` y recibe un [`EngineId`] opaco por cada uno.
//! `process_block` enruta los eventos por destino y suma la salida de cada
//! motor a los búferes del llamante, sin asignar memoria: el scratch por
//! motor se reserva en `prepare` y los eventos se filtran en un búfer
//! preasignado.

#![deny(unsafe_code)]

pub mod callback_load;
pub mod denormal;
pub mod insert;
pub mod level_meter;
pub mod mixer;
pub mod pdc;
pub mod reclaimer;
pub mod render;
pub mod studio;

pub use callback_load::{CallbackLoad, LoadSnapshot, LoadTimer, Permille};
pub use denormal::enable_flush_to_zero;
pub use insert::{AudioEffect, InsertChain, InsertSlot};
pub use level_meter::{BlockLevel, LevelMeter, LevelReading};
pub use mixer::{AuxBus, ChannelStrip, MasterBus, MAX_AUX_BUSES};
pub use pdc::{DelayLine, MAX_COMPENSATION};
pub use reclaimer::{Reclaimer, ReclaimerHandle};
pub use render::{bounce_studio, write_wav_i16, BounceConfig, BounceResult};
pub use studio::{StudioEngine, StudioTrack};

use sinter_kit_synth_api::{EngineEvent, EngineId, SynthEngine};

/// Host mínimo: registro, enrutado de eventos y mezcla aditiva.
pub struct EngineHost {
    engines: Vec<Box<dyn SynthEngine>>,
    scratch_l: Vec<f32>,
    scratch_r: Vec<f32>,
    routed: Vec<EngineEvent>,
    sample_rate: f32,
    max_block_size: usize,
}

impl Default for EngineHost {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineHost {
    /// Host vacío; registra motores con [`Self::register`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            engines: Vec::new(),
            scratch_l: Vec::new(),
            scratch_r: Vec::new(),
            routed: Vec::new(),
            sample_rate: 48_000.0,
            max_block_size: 0,
        }
    }

    /// Registra un motor y devuelve su destino opaco para eventos.
    ///
    /// Si el host ya estaba preparado, el motor se prepara al instante con
    /// la misma frecuencia y bloque máximo.
    pub fn register(&mut self, mut engine: Box<dyn SynthEngine>) -> EngineId {
        if self.max_block_size > 0 {
            engine.prepare(self.sample_rate, self.max_block_size);
        }
        let id = EngineId(self.engines.len() as u32);
        self.engines.push(engine);
        id
    }

    /// Número de motores registrados.
    #[must_use]
    pub fn len(&self) -> usize {
        self.engines.len()
    }

    /// `true` si no hay motores registrados.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.engines.is_empty()
    }

    /// Nombre del motor `id`, si existe.
    #[must_use]
    pub fn engine_name(&self, id: EngineId) -> Option<&str> {
        self.engines.get(id.0 as usize).map(|e| e.name())
    }

    /// Prepara todos los motores y reserva el scratch de mezcla.
    ///
    /// Fuera del hilo de audio: aquí sí se asigna memoria.
    pub fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        self.sample_rate = sample_rate;
        self.max_block_size = max_block_size;
        self.scratch_l = vec![0.0; max_block_size];
        self.scratch_r = vec![0.0; max_block_size];
        self.routed.reserve(1024);
        for engine in &mut self.engines {
            engine.prepare(sample_rate, max_block_size);
        }
    }

    /// Nota activada directa sobre un motor registrado.
    pub fn note_on(&mut self, id: EngineId, note: u8, velocity: f32) {
        if let Some(engine) = self.engines.get_mut(id.0 as usize) {
            engine.note_on(note, velocity);
        }
    }

    /// Nota liberada directa sobre un motor registrado.
    pub fn note_off(&mut self, id: EngineId, note: u8) {
        if let Some(engine) = self.engines.get_mut(id.0 as usize) {
            engine.note_off(note);
        }
    }

    /// Silencia todos los motores registrados.
    pub fn reset(&mut self) {
        for engine in &mut self.engines {
            engine.reset();
        }
    }

    /// Voces activas sumadas de todos los motores.
    #[must_use]
    pub fn active_voice_count(&self) -> usize {
        self.engines.iter().map(|e| e.active_voice_count()).sum()
    }

    /// Renderiza un bloque sumando cada motor a `output_l`/`output_r`.
    ///
    /// Los eventos se entregan solo a su destino; `EngineId::BROADCAST`
    /// llega a todos. Sin asignaciones si el bloque no supera el máximo de
    /// `prepare` y los eventos caben en el búfer de enrutado reservado.
    pub fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
    ) {
        let frames = output_l.len().min(output_r.len());
        for (index, engine) in self.engines.iter_mut().enumerate() {
            let id = EngineId(index as u32);
            self.routed.clear();
            self.routed.extend(
                events
                    .iter()
                    .filter(|e| e.target == id || e.target == EngineId::BROADCAST),
            );
            if frames <= self.scratch_l.len() {
                let scratch_l = &mut self.scratch_l[..frames];
                let scratch_r = &mut self.scratch_r[..frames];
                scratch_l.fill(0.0);
                scratch_r.fill(0.0);
                engine.process_block(scratch_l, scratch_r, &self.routed, self.sample_rate);
                for (out, sample) in output_l[..frames].iter_mut().zip(scratch_l.iter()) {
                    *out += sample;
                }
                for (out, sample) in output_r[..frames].iter_mut().zip(scratch_r.iter()) {
                    *out += sample;
                }
            } else {
                // Bloque mayor que el preparado: el contrato aditivo permite
                // renderizar directo sobre la salida sin scratch.
                engine.process_block(
                    &mut output_l[..frames],
                    &mut output_r[..frames],
                    &self.routed,
                    self.sample_rate,
                );
            }
        }
    }
}
