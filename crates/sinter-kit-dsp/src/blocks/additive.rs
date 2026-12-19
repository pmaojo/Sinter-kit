//! Síntesis aditiva: 32 parciales con amplitud y fase declarables,
//! preset armónico e inarmonicidad opcional (tipo cuerda/piano).

use super::Adsr;
use core::f32::consts::TAU;

pub const PARTIALS: usize = 32;

/// Voz aditiva monofónica; sin asignar en `process`.
#[derive(Debug, Clone)]
pub struct AdditiveVoice {
    /// Amplitud por parcial (índice 0 = fundamental).
    pub amps: [f32; PARTIALS],
    /// Fase inicial por parcial, en ciclos.
    pub phases: [f32; PARTIALS],
    /// Inarmonicidad B: f_n = n·f·sqrt(1 + B·n²). 0 = armónico puro.
    pub inharmonicity: f32,
    pub freq: f32,
    pub gain: f32,
    pub env: Adsr,
    phase: [f32; PARTIALS],
}

impl AdditiveVoice {
    #[must_use]
    pub fn new() -> Self {
        let mut voice = Self {
            amps: [0.0; PARTIALS],
            phases: [0.0; PARTIALS],
            inharmonicity: 0.0,
            freq: 440.0,
            gain: 0.8,
            env: Adsr::new(0.005, 0.8, 0.4, 0.4),
            phase: [0.0; PARTIALS],
        };
        voice.preset_harmonic(1.0);
        voice
    }

    /// Preset armónico: amplitud 1/n^rolloff.
    pub fn preset_harmonic(&mut self, rolloff: f32) {
        for (i, amp) in self.amps.iter_mut().enumerate() {
            *amp = libm::powf((i + 1) as f32, -rolloff.max(0.0));
        }
    }

    /// Preset de armónicos impares (tipo clarinete/órgano hueco).
    pub fn preset_odd(&mut self) {
        for (i, amp) in self.amps.iter_mut().enumerate() {
            *amp = if i % 2 == 0 {
                1.0 / (i + 1) as f32
            } else {
                0.0
            };
        }
    }

    pub fn note_on(&mut self, freq: f32) {
        self.freq = freq.max(1.0);
        self.phase = self.phases;
        self.env.trigger();
    }

    pub fn note_off(&mut self) {
        self.env.release();
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        let level = self.env.process(sample_rate);
        let b = self.inharmonicity.max(0.0);
        let mut sum = 0.0;
        let mut norm = 0.0;
        for i in 0..PARTIALS {
            let amp = self.amps[i].max(0.0);
            if amp <= 0.0 {
                continue;
            }
            let n = (i + 1) as f32;
            let f = n * self.freq * libm::sqrtf(1.0 + b * n * n);
            if f >= sample_rate * 0.48 {
                continue; // parcial sobre Nyquist: se omite, no aliasa
            }
            sum += amp * libm::sinf(TAU * self.phase[i]);
            norm += amp;
            self.phase[i] = (self.phase[i] + f / sample_rate).rem_euclid(1.0);
        }
        if norm <= 0.0 {
            return 0.0;
        }
        sum / norm.sqrt() * level * self.gain
    }
}

impl Default for AdditiveVoice {
    fn default() -> Self {
        Self::new()
    }
}
