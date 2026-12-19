//! Síntesis aditiva: 32 parciales con amplitud y fase declarables,
//! preset armónico e inarmonicidad opcional (tipo cuerda/piano).

use super::common::{Drift, Smooth};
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
    /// Drift analógico 0..1 (0 = afinación exacta).
    pub drift_amount: f32,
    phase: [f32; PARTIALS],
    drift: Drift,
    smooth_freq: Smooth,
    smooth_gain: Smooth,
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
            drift_amount: 0.0,
            phase: [0.0; PARTIALS],
            drift: Drift::new(),
            smooth_freq: Smooth::new(440.0, 3.0),
            smooth_gain: Smooth::new(0.8, 10.0),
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

    /// Identidad de voz para el drift determinista.
    pub fn set_voice_id(&mut self, voice_id: usize) {
        self.drift.set_voice_id(voice_id);
    }

    /// Snap de parámetros sin rampa (preset/reset).
    pub fn snap_params(&mut self) {
        self.smooth_freq.snap(self.freq);
        self.smooth_gain.snap(self.gain);
    }

    pub fn note_on(&mut self, freq: f32) {
        self.freq = freq.max(1.0);
        self.snap_params();
        self.phase = self.phases;
        self.env.trigger();
    }

    pub fn note_off(&mut self) {
        self.env.release();
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        self.drift.amount = self.drift_amount;
        let (pitch_mult, _) = self.drift.next(sample_rate);
        let freq = self.smooth_freq.tick(self.freq, sample_rate) * pitch_mult;
        let gain = self.smooth_gain.tick(self.gain, sample_rate);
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
            let f = n * freq * libm::sqrtf(1.0 + b * n * n);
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
        sum / norm.sqrt() * level * gain
    }
}

impl Default for AdditiveVoice {
    fn default() -> Self {
        Self::new()
    }
}
