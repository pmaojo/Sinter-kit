//! Motor Acid Kit: secuenciador 16 pasos + voz acid mono.
//!
//! Voz: sierra/cuadrada PolyBLEP → ladder ZDF con envolvente de
//! filtro (accent: decay corto + empujón de cutoff) → drive ADAA →
//! delay a tempo + reverb. Slide = glide sin redisparar envolventes.

use crate::pattern::{pattern_at, Pattern};
use crate::presets::{Preset, PRESETS};
use sinter_kit_dsp::{poly_blep, Delay, Drive, Reverb, ZdfLadder};

/// Parámetros del panel (normalizados salvo tempo y selectores).
#[derive(Debug, Clone, Copy)]
pub struct Params {
    pub tuning: f32,
    pub cutoff: f32,
    pub resonance: f32,
    pub env_mod: f32,
    pub decay: f32,
    pub accent: f32,
    pub tempo: f32,
    pub swing: f32,
    pub square: bool,
    pub drive: f32,
    pub delay_mix: f32,
    pub reverb_mix: f32,
    pub level: f32,
    pub transpose: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            tuning: 0.5,
            cutoff: 0.62,
            resonance: 0.78,
            env_mod: 0.65,
            decay: 0.42,
            accent: 0.7,
            tempo: 132.0,
            swing: 0.0,
            square: false,
            drive: 0.25,
            delay_mix: 0.22,
            reverb_mix: 0.12,
            level: 0.75,
            transpose: 0.0,
        }
    }
}

/// El instrumento completo: secuenciador + voz + efectos.
pub struct AcidEngine {
    pub params: Params,
    pub playing: bool,
    pub pattern: Pattern,
    pub bank: usize,
    pub pattern_index: usize,
    pub preset: Preset,
    // Secuenciador
    pub(crate) step: usize,
    pub(crate) samples_to_step: f32,
    pub(crate) gate_left: f32,
    started: bool,
    // Voz
    phase: f32,
    freq: f32,
    target_freq: f32,
    glide: bool,
    pub(crate) gate_on: bool,
    amp: f32,
    filter_env: f32,
    env_decay_s: f32,
    accent_amount: f32,
    pub(crate) manual_note: Option<u8>,
    pub(crate) manual_hold: bool,
    filter: ZdfLadder,
    drive: Drive,
    delay: Delay,
    reverb: Reverb,
    rng: u32,
}

impl Default for AcidEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AcidEngine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            params: Params::default(),
            playing: false,
            pattern: pattern_at(0, 0),
            bank: 0,
            pattern_index: 0,
            preset: PRESETS[0],
            step: 0,
            samples_to_step: 0.0,
            gate_left: 0.0,
            started: false,
            phase: 0.0,
            freq: 110.0,
            target_freq: 110.0,
            glide: false,
            gate_on: false,
            amp: 0.0,
            filter_env: 0.0,
            env_decay_s: 0.3,
            accent_amount: 0.0,
            manual_note: None,
            manual_hold: false,
            filter: ZdfLadder::new(),
            drive: Drive::new(),
            delay: Delay::new(1.5, 48_000.0),
            reverb: Reverb::new(48_000.0),
            rng: 0xACE5_3030,
        }
    }

    /// Carga patrón de banco/índice (descarta ediciones del actual).
    pub fn load_pattern(&mut self, bank: usize, index: usize) {
        self.bank = bank % 4;
        self.pattern_index = index % 8;
        self.pattern = pattern_at(self.bank, self.pattern_index);
    }

    /// Aleatoriza el patrón actual en escala menor (determinista por
    /// semilla interna que avanza: cada pulsación, línea nueva).
    pub fn randomize(&mut self) {
        let scale = [0i16, 0, 3, 5, 7, 10, 12, 15];
        for step in &mut self.pattern {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 17;
            self.rng ^= self.rng << 5;
            let r = self.rng;
            step.note = (45 + scale[(r % 8) as usize]) as u8;
            step.gate = !r.is_multiple_of(4);
            step.accent = r.is_multiple_of(5);
            step.slide = r.is_multiple_of(6) && step.gate;
        }
    }

    fn note_freq(&self, note: u8) -> f32 {
        let semis = f32::from(note) - 69.0
            + (self.params.tuning - 0.5) * 2.0
            + self.params.transpose.round();
        440.0 * 2.0_f32.powf(semis / 12.0)
    }

    pub(crate) fn trigger(&mut self, note: u8, accent: bool, slide: bool) {
        self.target_freq = self.note_freq(note);
        if slide && self.gate_on {
            // Slide real: glide sin redisparar envolventes ni fase.
            self.glide = true;
        } else {
            self.glide = false;
            self.freq = self.target_freq;
            self.filter_env = 1.0;
            let decay = (self.params.decay + self.preset.decay).clamp(0.0, 1.0);
            self.env_decay_s = 0.05 * 40.0_f32.powf(decay);
            if accent {
                // El accent acorta el decay y empuja el cutoff.
                self.env_decay_s *= 0.45;
            }
            self.accent_amount = if accent { self.params.accent } else { 0.0 };
        }
        self.gate_on = true;
    }

    /// Procesa un bloque estéreo sobrescribiendo la salida.
    pub fn process(&mut self, out_l: &mut [f32], out_r: &mut [f32], sample_rate: f32) {
        let p = self.params;
        let preset = self.preset;
        self.drive.drive = 0.8 + (p.drive + preset.drive).clamp(0.0, 1.0) * 9.0;
        self.drive.level = 0.75;
        self.delay.time_s = 60.0 / p.tempo.clamp(40.0, 300.0) * 0.75;
        self.delay.feedback = 0.38;
        self.delay.mix = (p.delay_mix + preset.delay).clamp(0.0, 0.85);
        self.reverb.mix = (p.reverb_mix + preset.reverb).clamp(0.0, 0.85);
        self.reverb.size = 0.65;
        let resonance = (p.resonance + preset.resonance).clamp(0.0, 0.98);
        let env_mod = (p.env_mod + preset.env_mod).clamp(0.0, 1.0);
        let base_cutoff = 70.0 * 2.0_f32.powf(p.cutoff.clamp(0.0, 1.0) * 6.5 + preset.cutoff_oct);

        for (l, r) in out_l.iter_mut().zip(out_r.iter_mut()) {
            if self.playing {
                if !self.started {
                    self.started = true;
                    self.step = 0;
                    self.samples_to_step = 0.0;
                }
                self.samples_to_step -= 1.0;
                if self.samples_to_step <= 0.0 {
                    self.advance_step(sample_rate);
                }
            } else {
                self.started = false;
                if self.manual_note.is_none() {
                    self.gate_on = false;
                }
            }
            if self.gate_left.is_finite() && self.gate_left > 0.0 {
                self.gate_left -= 1.0;
                if self.gate_left <= 0.0 {
                    if !self.manual_hold {
                        // Fin de preescucha: la voz vuelve al patrón.
                        self.manual_note = None;
                    }
                    if self.manual_note.is_none() {
                        self.gate_on = false;
                    }
                }
            }
            // Glide exponencial ~60 ms cuando hay slide.
            if self.glide {
                let k = 1.0 - (-1.0 / (0.06 * sample_rate)).exp();
                self.freq += (self.target_freq - self.freq) * k;
            } else {
                self.freq = self.target_freq;
            }
            // Envolventes: filtro decay exponencial, amp ataque/release.
            let env_k = (-1.0 / (self.env_decay_s.max(0.01) * sample_rate)).exp();
            self.filter_env *= env_k;
            let amp_target = if self.gate_on {
                0.55 + 0.45 * self.accent_amount
            } else {
                0.0
            };
            let amp_k = if amp_target > self.amp { 0.004 } else { 0.0006 };
            self.amp += (amp_target - self.amp) * (amp_k * 48_000.0 / sample_rate).min(1.0);

            let dt = (self.freq / sample_rate).clamp(0.0, 0.49);
            let raw = if p.square {
                let s = if self.phase < 0.5 { 1.0 } else { -1.0 };
                s + poly_blep(self.phase, dt) - poly_blep((self.phase + 0.5) % 1.0, dt)
            } else {
                2.0 * self.phase - 1.0 - poly_blep(self.phase, dt)
            };
            self.phase = (self.phase + dt) % 1.0;
            let cutoff = (base_cutoff
                * 2.0_f32.powf(
                    self.filter_env * env_mod * 4.5 + self.accent_amount * self.filter_env * 1.5,
                ))
            .clamp(30.0, sample_rate * 0.45);
            let filtered = self
                .filter
                .process_lp24(raw * self.amp, cutoff, resonance, sample_rate);
            let driven = self.drive.process(filtered, sample_rate);
            let wet = self.delay.process((driven, driven), sample_rate);
            let wet = self.reverb.process(wet);
            let out = wet.0 * p.level * 0.9;
            let out_r_v = wet.1 * p.level * 0.9;
            *l = out.clamp(-1.0, 1.0);
            *r = out_r_v.clamp(-1.0, 1.0);
        }
    }

    /// Silencia y reinicia el secuenciador.
    pub fn reset(&mut self) {
        self.gate_on = false;
        self.amp = 0.0;
        self.filter_env = 0.0;
        self.started = false;
        self.step = 0;
        self.filter.reset();
    }
}
