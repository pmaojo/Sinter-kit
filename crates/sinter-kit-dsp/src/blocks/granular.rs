//! Síntesis granular sobre buffer propio: pool fijo de granos con
//! ventana Hann, densidad/tamaño/posición/spray/pitch declarables.
//! Sin asignar en `process` (buffer y pool se reservan en `new`).

use super::Noise;
use core::f32::consts::PI;

const MAX_GRAINS: usize = 32;

#[derive(Debug, Clone, Copy, Default)]
struct Grain {
    active: bool,
    pos: f64,
    age: usize,
    len: usize,
    pitch: f64,
    amp: f32,
}

/// Voz granular mono.
#[derive(Debug, Clone)]
pub struct GranularVoice {
    buffer: Vec<f32>,
    grains: [Grain; MAX_GRAINS],
    /// Granos por segundo.
    pub density: f32,
    /// Duración de cada grano en segundos.
    pub grain_size_s: f32,
    /// Posición de lectura 0..1 en el buffer.
    pub position: f32,
    /// Dispersión aleatoria de posición 0..1.
    pub spray: f32,
    /// Ratio de pitch de los granos.
    pub pitch: f32,
    pub gain: f32,
    pub playing: bool,
    spawn_acc: f32,
    rng: Noise,
}

impl GranularVoice {
    /// Buffer por defecto: barrido senoidal propio de 2 s a 48 kHz.
    #[must_use]
    pub fn new() -> Self {
        let sr = 48_000usize;
        let mut buffer = vec![0.0f32; sr * 2];
        let mut phase = 0.0f64;
        for (i, s) in buffer.iter_mut().enumerate() {
            let t = i as f64 / sr as f64;
            let freq = 110.0 * libm::pow(2.0, t * 1.5);
            phase += freq / sr as f64;
            *s = (libm::sin(2.0 * core::f64::consts::PI * phase) * 0.8) as f32;
        }
        Self::with_buffer(buffer)
    }

    #[must_use]
    pub fn with_buffer(buffer: Vec<f32>) -> Self {
        Self {
            buffer,
            grains: [Grain::default(); MAX_GRAINS],
            density: 24.0,
            grain_size_s: 0.09,
            position: 0.25,
            spray: 0.15,
            pitch: 1.0,
            gain: 0.9,
            playing: false,
            spawn_acc: 0.0,
            rng: Noise::new(0x9e37_79b9),
        }
    }

    pub fn set_buffer(&mut self, buffer: Vec<f32>) {
        self.buffer = buffer;
        self.grains = [Grain::default(); MAX_GRAINS];
    }

    pub fn trigger(&mut self) {
        self.playing = true;
    }

    pub fn stop(&mut self) {
        self.playing = false;
    }

    fn spawn(&mut self, sample_rate: f32) {
        if self.buffer.is_empty() {
            return;
        }
        let Some(grain) = self.grains.iter_mut().find(|g| !g.active) else {
            return;
        };
        let jitter = self.rng.process() * self.spray.clamp(0.0, 1.0) * 0.5;
        let pos01 = (self.position + jitter).rem_euclid(1.0);
        grain.active = true;
        grain.pos = pos01 as f64 * self.buffer.len() as f64;
        grain.age = 0;
        grain.len = ((self.grain_size_s.clamp(0.005, 1.0) * sample_rate) as usize).max(16);
        grain.pitch = self.pitch.clamp(0.05, 8.0) as f64;
        grain.amp = 0.7 + 0.3 * self.rng.process().abs();
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        if self.playing {
            self.spawn_acc += self.density.clamp(0.0, 400.0) / sample_rate;
            while self.spawn_acc >= 1.0 {
                self.spawn_acc -= 1.0;
                self.spawn(sample_rate);
            }
        }
        let len = self.buffer.len();
        if len == 0 {
            return 0.0;
        }
        let mut sum = 0.0;
        let mut active = 0usize;
        for grain in &mut self.grains {
            if !grain.active {
                continue;
            }
            active += 1;
            let t = grain.age as f32 / grain.len as f32;
            let window = 0.5 - 0.5 * libm::cosf(2.0 * PI * t);
            let i = (grain.pos as usize) % len;
            let frac = (grain.pos - grain.pos.floor()) as f32;
            let a = self.buffer[i];
            let b = self.buffer[(i + 1) % len];
            sum += (a + (b - a) * frac) * window * grain.amp;
            grain.pos = (grain.pos + grain.pitch).rem_euclid(len as f64);
            grain.age += 1;
            if grain.age >= grain.len {
                grain.active = false;
            }
        }
        if active == 0 {
            return 0.0;
        }
        // Normalización suave por solape esperado.
        sum / (active as f32).sqrt() * self.gain
    }
}

impl Default for GranularVoice {
    fn default() -> Self {
        Self::new()
    }
}
