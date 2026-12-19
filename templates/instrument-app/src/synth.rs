//! Instrumento mínimo real: sierra PolyBLEP -> SVF ZDF paso bajo -> nivel.
//! Implementa el contrato `SynthEngine`; sin asignaciones en `process_block`.

use sinter_kit_dsp::{poly_blep, ZdfSvf};
use sinter_kit_synth_api::{EngineEvent, SynthEngine};

/// Parámetros normalizados 0..=1, los mismos que declara el panel YAML.
#[derive(Debug, Clone, Copy)]
pub struct Params {
    pub cutoff: f32,
    pub resonance: f32,
    pub level: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            cutoff: 0.72,
            resonance: 0.45,
            level: 0.68,
        }
    }
}

/// Sinte monofónico de la plantilla.
pub struct MonoSynth {
    params: Params,
    filter: ZdfSvf,
    phase: f32,
    note: Option<u8>,
    velocity: f32,
    gate: f32,
}

impl MonoSynth {
    #[must_use]
    pub fn new(params: Params) -> Self {
        Self {
            params,
            filter: ZdfSvf::default(),
            phase: 0.0,
            note: None,
            velocity: 0.0,
            gate: 0.0,
        }
    }

    /// Aplica un binding del panel (`filter.cutoff`, ...). `false` si no existe.
    pub fn set_binding(&mut self, binding: &str, value: f32) -> bool {
        let v = value.clamp(0.0, 1.0);
        match binding {
            "filter.cutoff" => self.params.cutoff = v,
            "filter.resonance" => self.params.resonance = v,
            "amp.level" => self.params.level = v,
            _ => return false,
        }
        true
    }

    fn freq(note: u8) -> f32 {
        440.0 * 2.0_f32.powf((f32::from(note) - 69.0) / 12.0)
    }
}

impl SynthEngine for MonoSynth {
    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        sample_rate: f32,
    ) {
        for event in events {
            if event.is_note_on() {
                if let (Some(note), Some(vel)) = (event.note(), event.velocity()) {
                    self.note_on(note, vel);
                }
            } else if event.is_note_off() {
                if let Some(note) = event.note() {
                    self.note_off(note);
                }
            }
        }
        // Cutoff exponencial 80 Hz..12 kHz desde el valor normalizado.
        let cutoff_hz = 80.0 * 150.0_f32.powf(self.params.cutoff);
        let q = 0.5 + self.params.resonance * 8.0;
        self.filter.set_params(cutoff_hz, q, sample_rate);
        let dt = self.note.map_or(0.0, |n| Self::freq(n) / sample_rate);
        for (l, r) in output_l.iter_mut().zip(output_r.iter_mut()) {
            // Gate con ataque/release cortos: sin clics, sin envolvente completa.
            let target = if self.note.is_some() { 1.0 } else { 0.0 };
            self.gate += (target - self.gate) * 0.002;
            let saw = if dt > 0.0 {
                let s = 2.0 * self.phase - 1.0 - poly_blep(self.phase, dt);
                self.phase = (self.phase + dt) % 1.0;
                s
            } else {
                0.0
            };
            let (lp, ..) = self.filter.process(saw * self.gate * self.velocity);
            let out = lp * self.params.level * 0.55;
            *l += out;
            *r += out;
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32) {
        self.note = Some(note);
        self.velocity = velocity.clamp(0.0, 1.0);
    }

    fn note_off(&mut self, note: u8) {
        if self.note == Some(note) {
            self.note = None;
        }
    }

    fn reset(&mut self) {
        self.note = None;
        self.gate = 0.0;
        self.filter.reset();
    }

    fn active_voice_count(&self) -> usize {
        usize::from(self.note.is_some())
    }

    fn name(&self) -> &str {
        "mono-synth"
    }
}
