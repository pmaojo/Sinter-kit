//! Wavetable procedural: frames generados por suma de armónicos con
//! caída espectral creciente (sin samples de terceros) y morph lineal
//! entre frames. Sin asignar en `process`.

use super::common::{Drift, Smooth};
use super::Adsr;
use crate::{DynOversampler, OversampleFactor};
use core::f32::consts::TAU;

pub const WT_FRAMES: usize = 8;
pub const WT_LEN: usize = 1024;

/// Tabla de ondas generada en `new` (asigna una vez).
#[derive(Debug, Clone)]
pub struct Wavetable {
    frames: Vec<f32>,
}

impl Wavetable {
    /// Frame 0 casi senoidal; frame final brillante tipo sierra suave.
    #[must_use]
    pub fn procedural() -> Self {
        let mut frames = vec![0.0f32; WT_FRAMES * WT_LEN];
        for f in 0..WT_FRAMES {
            let t = f as f32 / (WT_FRAMES - 1) as f32;
            let rolloff = 2.2 - 1.5 * t; // exponente 1/h^rolloff
            let harmonics = 1 + (31.0 * t) as usize;
            let mut peak = 0.0f32;
            for n in 0..WT_LEN {
                let p = n as f32 / WT_LEN as f32;
                let mut v = 0.0;
                for h in 1..=harmonics {
                    let amp = libm::powf(h as f32, -rolloff);
                    v += amp * libm::sinf(TAU * h as f32 * p);
                }
                frames[f * WT_LEN + n] = v;
                peak = peak.max(v.abs());
            }
            if peak > 0.0 {
                for n in 0..WT_LEN {
                    frames[f * WT_LEN + n] /= peak;
                }
            }
        }
        Self { frames }
    }

    fn sample_frame(&self, frame: usize, phase: f32) -> f32 {
        let pos = phase.rem_euclid(1.0) * WT_LEN as f32;
        let i = pos as usize % WT_LEN;
        let frac = pos - pos.floor();
        let a = self.frames[frame * WT_LEN + i];
        let b = self.frames[frame * WT_LEN + (i + 1) % WT_LEN];
        a + (b - a) * frac
    }

    /// Muestra con morph: `position` 0..1 recorre los frames.
    #[must_use]
    pub fn sample(&self, position: f32, phase: f32) -> f32 {
        let pos = position.clamp(0.0, 1.0) * (WT_FRAMES - 1) as f32;
        let f0 = (pos as usize).min(WT_FRAMES - 1);
        let f1 = (f0 + 1).min(WT_FRAMES - 1);
        let mix = pos - f0 as f32;
        self.sample_frame(f0, phase) * (1.0 - mix) + self.sample_frame(f1, phase) * mix
    }
}

/// Voz wavetable con envolvente de amplitud y morph declarable.
#[derive(Debug, Clone)]
pub struct WavetableVoice {
    pub table: Wavetable,
    /// Posición de morph 0..1 (modulable por muestra).
    pub position: f32,
    pub freq: f32,
    pub gain: f32,
    pub env: Adsr,
    /// Drift analógico 0..1 (0 = afinación exacta).
    pub drift_amount: f32,
    phase: f32,
    drift: Drift,
    smooth_freq: Smooth,
    smooth_position: Smooth,
    smooth_gain: Smooth,
    oversampler: DynOversampler,
}

impl WavetableVoice {
    #[must_use]
    pub fn new() -> Self {
        Self {
            table: Wavetable::procedural(),
            position: 0.3,
            freq: 440.0,
            gain: 0.8,
            env: Adsr::new(0.01, 0.4, 0.7, 0.3),
            drift_amount: 0.0,
            phase: 0.0,
            drift: Drift::new(),
            smooth_freq: Smooth::new(440.0, 3.0),
            smooth_position: Smooth::new(0.3, 10.0),
            smooth_gain: Smooth::new(0.8, 10.0),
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
        self.smooth_position.snap(self.position);
        self.smooth_gain.snap(self.gain);
    }

    pub fn note_on(&mut self, freq: f32) {
        self.freq = freq.max(1.0);
        self.snap_params();
        self.phase = 0.0;
        self.env.trigger();
    }

    pub fn note_off(&mut self) {
        self.env.release();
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
        let position = self.smooth_position.tick(self.position, sample_rate);
        let gain = self.smooth_gain.tick(self.gain, sample_rate);
        let level = self.env.process(sample_rate);
        let out = self.table.sample(position, self.phase) * level * gain;
        let dt = (freq / sample_rate).clamp(0.0, 0.49);
        self.phase = (self.phase + dt).rem_euclid(1.0);
        out
    }
}

impl Default for WavetableVoice {
    fn default() -> Self {
        Self::new()
    }
}
