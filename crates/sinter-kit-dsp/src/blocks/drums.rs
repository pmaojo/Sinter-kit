//! Drum synth por síntesis: kick (seno con pitch env), snare (ruido +
//! cuerpo) y hat (parciales metálicos + ruido paso-alto). Sin asignar.

use super::Noise;
use core::f32::consts::TAU;

#[derive(Debug, Clone, Copy, Default)]
struct Hit {
    level: f32,
    phase: f32,
    time_s: f32,
}

/// Batería sintetizada mono con parámetros declarables.
#[derive(Debug, Clone)]
pub struct DrumSynth {
    kick: Hit,
    snare: Hit,
    hat: Hit,
    hat_open: bool,
    noise: Noise,
    noise_lp: f32,
    /// Tono base del kick en Hz.
    pub kick_tune: f32,
    /// Caída del kick en segundos.
    pub kick_decay_s: f32,
    /// Mezcla de ruido del snare 0..1.
    pub snare_noise: f32,
    pub gain: f32,
}

impl DrumSynth {
    #[must_use]
    pub fn new() -> Self {
        Self {
            kick: Hit::default(),
            snare: Hit::default(),
            hat: Hit::default(),
            hat_open: false,
            noise: Noise::new(0xfeed_face),
            noise_lp: 0.0,
            kick_tune: 48.0,
            kick_decay_s: 0.42,
            snare_noise: 0.65,
            gain: 0.65,
        }
    }

    pub fn trigger_kick(&mut self, velocity: f32) {
        self.kick = Hit {
            level: velocity.clamp(0.0, 1.0),
            phase: 0.0,
            time_s: 0.0,
        };
    }

    pub fn trigger_snare(&mut self, velocity: f32) {
        self.snare = Hit {
            level: velocity.clamp(0.0, 1.0),
            phase: 0.0,
            time_s: 0.0,
        };
    }

    pub fn trigger_hat(&mut self, velocity: f32, open: bool) {
        self.hat = Hit {
            level: velocity.clamp(0.0, 1.0),
            phase: 0.0,
            time_s: 0.0,
        };
        self.hat_open = open;
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        let dt = 1.0 / sample_rate.max(1.0);
        let mut out = 0.0;

        if self.kick.level > 0.000_1 {
            let t = self.kick.time_s;
            let freq = self.kick_tune + 130.0 * libm::expf(-t * 55.0);
            self.kick.phase = (self.kick.phase + freq * dt).rem_euclid(1.0);
            let env = libm::expf(-t / self.kick_decay_s.max(0.03));
            out += libm::tanhf(libm::sinf(TAU * self.kick.phase) * 1.6) * env * self.kick.level;
            self.kick.time_s += dt;
            if env < 0.001 {
                self.kick.level = 0.0;
            }
        }

        let white = self.noise.process();
        self.noise_lp += (white - self.noise_lp) * 0.12;
        let high = white - self.noise_lp;

        if self.snare.level > 0.000_1 {
            let t = self.snare.time_s;
            self.snare.phase = (self.snare.phase + 186.0 * dt).rem_euclid(1.0);
            let body = libm::sinf(TAU * self.snare.phase) * libm::expf(-t / 0.09);
            let snap = high * libm::expf(-t / 0.13);
            let mix = self.snare_noise.clamp(0.0, 1.0);
            out += (body * (1.0 - mix) + snap * mix) * self.snare.level;
            self.snare.time_s += dt;
            if t > 0.6 {
                self.snare.level = 0.0;
            }
        }

        if self.hat.level > 0.000_1 {
            let t = self.hat.time_s;
            let decay = if self.hat_open { 0.3 } else { 0.055 };
            // Parciales metálicos inarmónicos tipo platillo.
            let mut metal = 0.0;
            for (i, ratio) in [1.0f32, 1.34, 1.67, 2.21].iter().enumerate() {
                let f = 5_900.0 * ratio;
                if f < sample_rate * 0.48 {
                    metal += libm::sinf(TAU * (self.hat.phase * ratio + i as f32 * 0.13));
                }
            }
            self.hat.phase = (self.hat.phase + 5_900.0 * dt).rem_euclid(1.0);
            let env = libm::expf(-t / decay);
            out += (metal * 0.06 + high * 0.45) * env * self.hat.level;
            self.hat.time_s += dt;
            if env < 0.001 {
                self.hat.level = 0.0;
            }
        }

        (out * self.gain).clamp(-1.2, 1.2)
    }
}

impl Default for DrumSynth {
    fn default() -> Self {
        Self::new()
    }
}
