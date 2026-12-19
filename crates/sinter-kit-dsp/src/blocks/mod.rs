//! Bloques DSP componibles: oscilador, ruido, VCA, delay, reverb,
//! chorus, compresor y reproductor de muestra. Sin asignar en `process`:
//! los buffers se reservan en `new`/`prepare`.

use crate::{poly_blep, ZdfLadder};

mod additive;
mod drums;
mod env;
mod fm;
mod fx;
mod granular;
mod pd;
mod physical;
mod wavetable;
pub use additive::{AdditiveVoice, PARTIALS};
pub use drums::DrumSynth;
pub use env::Adsr;
pub use fm::{FmAlgorithm, FmOperator, FmVoice};
pub use fx::{Chorus, Compressor, Delay, Reverb};
pub use granular::GranularVoice;
pub use pd::PhaseDistortionVoice;
pub use physical::{KarplusString, Membrane, Tube};
pub use wavetable::{Wavetable, WavetableVoice, WT_FRAMES, WT_LEN};

#[cfg(test)]
#[path = "synth_tests.rs"]
mod synth_tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Saw,
    Square,
    Triangle,
}

/// Oscilador con PolyBLEP en sierra/cuadrada.
#[derive(Debug, Clone)]
pub struct Oscillator {
    pub wave: Wave,
    phase: f32,
    pub freq: f32,
    pub pulse_width: f32,
}
impl Oscillator {
    #[must_use]
    pub fn new(wave: Wave) -> Self {
        Self {
            wave,
            phase: 0.0,
            freq: 440.0,
            pulse_width: 0.5,
        }
    }
    pub fn reset(&mut self) {
        self.phase = 0.0;
    }
    pub fn process(&mut self, sample_rate: f32) -> f32 {
        let dt = (self.freq / sample_rate).clamp(0.0, 0.49);
        let p = self.phase;
        let mut out = match self.wave {
            Wave::Sine => libm::sinf(2.0 * core::f32::consts::PI * p),
            Wave::Saw => 2.0 * p - 1.0 - poly_blep(p, dt),
            Wave::Square => {
                let pw = self.pulse_width.clamp(0.05, 0.95);
                let mut v = if p < pw { 1.0 } else { -1.0 };
                v += poly_blep(p, dt);
                v -= poly_blep((p - pw).rem_euclid(1.0), dt);
                v
            }
            Wave::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
        };
        if !out.is_finite() {
            out = 0.0;
        }
        self.phase = (p + dt).rem_euclid(1.0);
        out
    }
}

/// Ruido blanco/rosa determinista (xorshift, sin asignar).
#[derive(Debug, Clone)]
pub struct Noise {
    state: u32,
    pink: [f32; 3],
    pub pink_mix: f32,
}
impl Noise {
    #[must_use]
    pub fn new(seed: u32) -> Self {
        Self {
            state: seed.max(1),
            pink: [0.0; 3],
            pink_mix: 0.0,
        }
    }
    pub fn process(&mut self) -> f32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        let white = (x as f32 / u32::MAX as f32) * 2.0 - 1.0;
        self.pink[0] = 0.997 * self.pink[0] + 0.029 * white;
        self.pink[1] = 0.985 * self.pink[1] + 0.032 * white;
        self.pink[2] = 0.950 * self.pink[2] + 0.048 * white;
        let pink = (self.pink[0] + self.pink[1] + self.pink[2]) * 3.0;
        white * (1.0 - self.pink_mix.clamp(0.0, 1.0))
            + pink.clamp(-1.0, 1.0) * self.pink_mix.clamp(0.0, 1.0)
    }
}

/// VCA con ganancia suavizada (sin clics).
#[derive(Debug, Clone)]
pub struct Vca {
    gain: f32,
    pub target: f32,
}
impl Vca {
    #[must_use]
    pub fn new() -> Self {
        Self {
            gain: 0.0,
            target: 1.0,
        }
    }
    pub fn process(&mut self, input: f32) -> f32 {
        self.gain += (self.target.clamp(0.0, 2.0) - self.gain) * 0.002;
        input * self.gain
    }
}
impl Default for Vca {
    fn default() -> Self {
        Self::new()
    }
}

/// Reproductor de muestra mono con pitch por ratio y loop opcional.
#[derive(Debug, Clone)]
pub struct SamplePlayer {
    data: Vec<f32>,
    pos: f64,
    pub playing: bool,
    pub looping: bool,
    pub gain: f32,
}
impl SamplePlayer {
    #[must_use]
    pub fn new(data: Vec<f32>) -> Self {
        Self {
            data,
            pos: 0.0,
            playing: false,
            looping: false,
            gain: 1.0,
        }
    }
    pub fn trigger(&mut self) {
        self.pos = 0.0;
        self.playing = true;
    }
    pub fn stop(&mut self) {
        self.playing = false;
    }
    pub fn process(&mut self, ratio: f64) -> f32 {
        if !self.playing || self.data.is_empty() {
            return 0.0;
        }
        let i = self.pos as usize;
        if i >= self.data.len() {
            if self.looping {
                self.pos = 0.0;
            } else {
                self.playing = false;
                return 0.0;
            }
        }
        let i = (self.pos as usize).min(self.data.len() - 1);
        let frac = (self.pos - i as f64) as f32;
        let a = self.data[i];
        let b = self.data[(i + 1).min(self.data.len() - 1)];
        self.pos += ratio.max(0.01);
        (a + (b - a) * frac) * self.gain
    }
}

/// Voz de sinte lista para componer: oscilador → ladder → VCA.
#[derive(Debug, Clone)]
pub struct SynthVoice {
    pub osc: Oscillator,
    pub filter: ZdfLadder,
    pub vca: Vca,
    pub cutoff: f32,
    pub resonance: f32,
}
impl SynthVoice {
    #[must_use]
    pub fn new(wave: Wave) -> Self {
        Self {
            osc: Oscillator::new(wave),
            filter: ZdfLadder::new(),
            vca: Vca::new(),
            cutoff: 2_000.0,
            resonance: 0.3,
        }
    }
    pub fn process(&mut self, sample_rate: f32) -> f32 {
        let raw = self.osc.process(sample_rate);
        let filtered = self
            .filter
            .process_lp24(raw, self.cutoff, self.resonance, sample_rate);
        self.vca.process(filtered)
    }
}
