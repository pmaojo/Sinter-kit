//! Phase distortion (tipo CZ): la fase de un seno se deforma con una
//! envolvente, generando armónicos sin filtro. Coste mínimo.

use super::Adsr;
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
    phase: f32,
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
            phase: 0.0,
        }
    }

    pub fn note_on(&mut self, freq: f32) {
        self.freq = freq.max(1.0);
        self.phase = 0.0;
        self.env.trigger();
        self.amp_env.trigger();
    }

    pub fn note_off(&mut self) {
        self.env.release();
        self.amp_env.release();
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        let amount = (self.amount.clamp(0.0, 1.0) * self.env.process(sample_rate)).clamp(0.0, 0.98);
        let amp = self.amp_env.process(sample_rate);
        // Deformación: la primera mitad del ciclo se comprime hacia el
        // punto de quiebre según `amount`; amount 0 = seno puro.
        let bp = self.breakpoint.clamp(0.1, 0.9);
        let p = self.phase;
        let warped = if p < bp {
            let x = p / bp;
            bp * (x + amount * (x * x - x) * 0.9)
        } else {
            let x = (p - bp) / (1.0 - bp);
            bp + (1.0 - bp) * (x + amount * (x - x * x) * 0.9)
        };
        let out = libm::sinf(TAU * warped.rem_euclid(1.0)) * amp * self.gain;
        let dt = (self.freq / sample_rate).clamp(0.0, 0.49);
        self.phase = (p + dt).rem_euclid(1.0);
        out
    }
}

impl Default for PhaseDistortionVoice {
    fn default() -> Self {
        Self::new()
    }
}
