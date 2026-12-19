//! Phase distortion (tipo CZ): la fase de un seno se deforma con una
//! envolvente, generando armónicos sin filtro. Coste mínimo.

use super::common::{Drift, Smooth};
use super::Adsr;
use crate::{DynOversampler, OversampleFactor};
use core::f32::consts::TAU;

/// Voz de distorsión de fase monofónica.
#[derive(Debug, Clone)]
pub struct PhaseDistortionVoice {
    /// Cantidad de deformación 0..1 (modulada por `env`).
    pub amount: f32,
    /// Punto de quiebre de la fase 0.1..0.9 (timbre).
    pub breakpoint: f32,
    pub freq: f32,
    pub gain: f32,
    pub env: Adsr,
    pub amp_env: Adsr,
    /// Drift analógico 0..1 (0 = afinación exacta).
    pub drift_amount: f32,
    phase: f32,
    drift: Drift,
    smooth_freq: Smooth,
    smooth_amount: Smooth,
    smooth_breakpoint: Smooth,
    smooth_gain: Smooth,
    oversampler: DynOversampler,
}

impl PhaseDistortionVoice {
    #[must_use]
    pub fn new() -> Self {
        Self {
            amount: 0.85,
            breakpoint: 0.32,
            freq: 440.0,
            gain: 0.85,
            env: Adsr::new(0.002, 0.35, 0.25, 0.2),
            amp_env: Adsr::new(0.004, 0.5, 0.6, 0.25),
            drift_amount: 0.0,
            phase: 0.0,
            drift: Drift::new(),
            smooth_freq: Smooth::new(440.0, 3.0),
            smooth_amount: Smooth::new(0.85, 10.0),
            smooth_breakpoint: Smooth::new(0.32, 10.0),
            smooth_gain: Smooth::new(0.85, 10.0),
            oversampler: DynOversampler::with_factor(OversampleFactor::Off),
        }
    }

    /// Identidad de voz para el drift determinista.
    pub fn set_voice_id(&mut self, voice_id: usize) {
        self.drift.set_voice_id(voice_id);
    }

    /// Opción de calidad: sobremuestreo de la voz (defecto `Off`).
    pub fn set_oversample(&mut self, factor: OversampleFactor) {
        self.oversampler.set_factor(factor);
    }

    /// Latencia del sobremuestreo en muestras base.
    #[must_use]
    pub fn latency_samples(&self) -> usize {
        self.oversampler.latency_samples()
    }

    /// Snap de parámetros sin rampa (preset/reset).
    pub fn snap_params(&mut self) {
        self.smooth_freq.snap(self.freq);
        self.smooth_amount.snap(self.amount);
        self.smooth_breakpoint.snap(self.breakpoint);
        self.smooth_gain.snap(self.gain);
    }

    pub fn note_on(&mut self, freq: f32) {
        self.freq = freq.max(1.0);
        self.snap_params();
        self.phase = 0.0;
        self.env.trigger();
        self.amp_env.trigger();
    }

    pub fn note_off(&mut self) {
        self.env.release();
        self.amp_env.release();
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        let factor = self.oversampler.factor().multiplier();
        if factor == 1 {
            return self.process_at(sample_rate);
        }
        let mut hi = [0.0f32; 8];
        for slot in &mut hi[..factor] {
            *slot = self.process_at(sample_rate * factor as f32);
        }
        self.oversampler.downsample_from(&hi[..factor])
    }

    fn process_at(&mut self, sample_rate: f32) -> f32 {
        self.drift.amount = self.drift_amount;
        let (pitch_mult, _) = self.drift.next(sample_rate);
        let freq = self.smooth_freq.tick(self.freq, sample_rate) * pitch_mult;
        let amount = (self
            .smooth_amount
            .tick(self.amount, sample_rate)
            .clamp(0.0, 1.0)
            * self.env.process(sample_rate))
        .clamp(0.0, 0.98);
        let amp = self.amp_env.process(sample_rate);
        // Deformación: la primera mitad del ciclo se comprime hacia el
        // punto de quiebre según `amount`; amount 0 = seno puro.
        let bp = self
            .smooth_breakpoint
            .tick(self.breakpoint, sample_rate)
            .clamp(0.1, 0.9);
        let p = self.phase;
        let warped = if p < bp {
            let x = p / bp;
            bp * (x + amount * (x * x - x) * 0.9)
        } else {
            let x = (p - bp) / (1.0 - bp);
            bp + (1.0 - bp) * (x + amount * (x - x * x) * 0.9)
        };
        let out = libm::sinf(TAU * warped.rem_euclid(1.0))
            * amp
            * self.smooth_gain.tick(self.gain, sample_rate);
        let dt = (freq / sample_rate).clamp(0.0, 0.49);
        self.phase = (p + dt).rem_euclid(1.0);
        out
    }
}

impl Default for PhaseDistortionVoice {
    fn default() -> Self {
        Self::new()
    }
}
