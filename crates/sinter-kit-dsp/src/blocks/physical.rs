//! Modelado físico sencillo: cuerda Karplus-Strong, tubo con
//! realimentación y membrana modal. Buffers reservados en `new`;
//! sin asignar en `process`.

use super::Noise;
use core::f32::consts::TAU;

const MAX_DELAY: usize = 8192; // ~5.9 Hz a 48 kHz

/// Cuerda pulsada Karplus-Strong con retardo fraccional.
#[derive(Debug, Clone)]
pub struct KarplusString {
    line: Vec<f32>,
    write: usize,
    period: f32,
    /// Amortiguación 0..1 (1 = sustain largo).
    pub damping: f32,
    /// Brillo 0..1: mezcla del filtro de lazo.
    pub brightness: f32,
    pub gain: f32,
    rng: Noise,
    active: bool,
    prev: f32,
}

impl KarplusString {
    #[must_use]
    pub fn new() -> Self {
        Self {
            line: vec![0.0; MAX_DELAY],
            write: 0,
            period: 100.0,
            damping: 0.996,
            brightness: 0.5,
            gain: 0.9,
            rng: Noise::new(0x1234_5678),
            active: false,
            prev: 0.0,
        }
    }

    pub fn pluck(&mut self, freq: f32, velocity: f32, sample_rate: f32) {
        self.period = (sample_rate / freq.clamp(20.0, 8_000.0)).clamp(2.0, MAX_DELAY as f32 - 2.0);
        let n = self.period as usize;
        // Excitación: desplazamiento triangular (posición de púa 0.2,
        // serie 1/k² con fundamental dominante) mezclado con ruido
        // según brillo.
        let b = self.brightness.clamp(0.0, 1.0);
        let mut prev = 0.0;
        for i in 0..n {
            let x = i as f32 / n as f32;
            let tri = if x < 0.2 { x / 0.2 } else { (1.0 - x) / 0.8 };
            let noise = self.rng.process();
            prev += (noise - prev) * 0.08;
            self.line[i] = velocity.clamp(0.0, 1.0) * ((1.0 - b) * (tri - 0.5) * 1.4 + b * prev);
        }
        self.write = n % MAX_DELAY;
        self.active = true;
        self.prev = 0.0;
    }

    pub fn process(&mut self) -> f32 {
        if !self.active {
            return 0.0;
        }
        let read = (self.write as f32 - self.period).rem_euclid(MAX_DELAY as f32);
        let i = read as usize % MAX_DELAY;
        let frac = read - read.floor();
        let a = self.line[i];
        let b = self.line[(i + 1) % MAX_DELAY];
        let delayed = a + (b - a) * frac;
        // Filtro de lazo clásico KS: media con la muestra anterior.
        let filtered = 0.5 * (delayed + self.prev);
        self.prev = delayed;
        self.line[self.write] = filtered * self.damping.clamp(0.9, 0.999_9);
        self.write = (self.write + 1) % MAX_DELAY;
        delayed * self.gain
    }
}

impl Default for KarplusString {
    fn default() -> Self {
        Self::new()
    }
}

/// Tubo resonante excitado por soplido (ruido con envolvente de ataque).
#[derive(Debug, Clone)]
pub struct Tube {
    line: Vec<f32>,
    write: usize,
    period: f32,
    lp: f32,
    breath: f32,
    breath_target: f32,
    /// Realimentación del lazo 0..0.98.
    pub feedback: f32,
    pub gain: f32,
    rng: Noise,
}

impl Tube {
    #[must_use]
    pub fn new() -> Self {
        Self {
            line: vec![0.0; MAX_DELAY],
            write: 0,
            period: 100.0,
            lp: 0.0,
            breath: 0.0,
            breath_target: 0.0,
            feedback: 0.92,
            gain: 0.9,
            rng: Noise::new(0x0bad_f00d),
        }
    }

    pub fn note_on(&mut self, freq: f32, sample_rate: f32) {
        self.period = (sample_rate / freq.clamp(20.0, 8_000.0)).clamp(2.0, MAX_DELAY as f32 - 2.0);
        self.breath_target = 1.0;
    }

    pub fn note_off(&mut self) {
        self.breath_target = 0.0;
    }

    pub fn process(&mut self) -> f32 {
        self.breath += (self.breath_target - self.breath) * 0.001;
        let read = (self.write as f32 - self.period).rem_euclid(MAX_DELAY as f32);
        let i = read as usize % MAX_DELAY;
        let frac = read - read.floor();
        let delayed = self.line[i] + (self.line[(i + 1) % MAX_DELAY] - self.line[i]) * frac;
        self.lp += (delayed - self.lp) * 0.35;
        let excitation = self.rng.process() * 0.25 * self.breath;
        let input = excitation + self.lp * self.feedback.clamp(0.0, 0.98);
        self.line[self.write] = libm::tanhf(input);
        self.write = (self.write + 1) % MAX_DELAY;
        delayed * self.gain
    }
}

impl Default for Tube {
    fn default() -> Self {
        Self::new()
    }
}

/// Membrana modal: modos con ratios de Bessel aproximados y caída
/// exponencial por modo (tambor afinado).
#[derive(Debug, Clone)]
pub struct Membrane {
    ratios: [f32; 6],
    amps: [f32; 6],
    phases: [f32; 6],
    decays: [f32; 6],
    freq: f32,
    level: f32,
    pub gain: f32,
    /// Tiempo de caída global en segundos.
    pub decay_s: f32,
}

impl Membrane {
    #[must_use]
    pub fn new() -> Self {
        Self {
            ratios: [1.0, 1.594, 2.136, 2.295, 2.653, 2.918],
            amps: [1.0, 0.7, 0.5, 0.42, 0.3, 0.22],
            phases: [0.0; 6],
            decays: [1.0, 1.6, 2.2, 2.6, 3.2, 3.8],
            freq: 110.0,
            level: 0.0,
            gain: 0.9,
            decay_s: 0.9,
        }
    }

    pub fn strike(&mut self, freq: f32, velocity: f32) {
        self.freq = freq.clamp(30.0, 2_000.0);
        self.level = velocity.clamp(0.0, 1.0);
        self.phases = [0.0; 6];
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        if self.level <= 0.000_1 {
            return 0.0;
        }
        let mut sum = 0.0;
        for m in 0..6 {
            let f = self.freq * self.ratios[m];
            if f < sample_rate * 0.48 {
                let env = libm::expf(-self.decays[m] / self.decay_s.max(0.05) * (1.0 - self.level));
                sum += self.amps[m] * env * libm::sinf(TAU * self.phases[m]);
                self.phases[m] = (self.phases[m] + f / sample_rate).rem_euclid(1.0);
            }
        }
        self.level *= libm::expf(-3.0 / (self.decay_s.max(0.05) * sample_rate));
        sum * self.level * self.gain * 0.35
    }
}

impl Default for Membrane {
    fn default() -> Self {
        Self::new()
    }
}
