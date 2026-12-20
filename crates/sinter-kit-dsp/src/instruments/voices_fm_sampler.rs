//! FM polifónico (6 × `FmVoice` existente, 4 algoritmos del kit) y
//! sampler por slices: loop propio sintetizado en el constructor
//! (sin assets), cortado en 16 slices reproducidos sin asignar, con
//! filtro, transposición y modos one-shot/gate.

use super::{midi_freq, Synth};
use crate::blocks::{Adsr, DrumSynth, FmAlgorithm, FmVoice};
use crate::ZdfLadder;

/// FM synth: 6 voces `FmVoice` con parámetros comunes.
pub(crate) struct FmSynth {
    voices: [FmVoice; 6],
    notes: [u8; 6],
    held: [bool; 6],
    ages: [u32; 6],
    volume: f32,
}
impl Default for FmSynth {
    fn default() -> Self {
        Self {
            voices: core::array::from_fn(|_| FmVoice::new()),
            notes: [0; 6],
            held: [false; 6],
            ages: [0; 6],
            volume: 0.72,
        }
    }
}
impl Synth for FmSynth {
    fn note_on(&mut self, note: u8, velocity: f32, _sr: f32) {
        let idx = self
            .voices
            .iter()
            .position(|v| !v.is_active())
            .unwrap_or_else(|| {
                self.ages
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, age)| **age)
                    .map_or(0, |(i, _)| i)
            });
        self.notes[idx] = note;
        self.held[idx] = true;
        self.ages[idx] = 0;
        self.voices[idx].gain = 0.85 * velocity;
        self.voices[idx].note_on(midi_freq(note));
    }
    fn note_off(&mut self, note: u8) {
        for i in 0..6 {
            if self.held[i] && self.notes[i] == note {
                self.held[i] = false;
                self.voices[i].note_off();
            }
        }
    }
    fn set(&mut self, id: &str, value: f32) {
        if id == "volume" {
            self.volume = value;
            return;
        }
        for v in &mut self.voices {
            match id {
                "algorithm" => {
                    v.algorithm = match value.round() as i32 {
                        1 => FmAlgorithm::Pairs,
                        2 => FmAlgorithm::Parallel,
                        3 => FmAlgorithm::Additive,
                        _ => FmAlgorithm::Stack,
                    }
                }
                "index" => v.index = value,
                "feedback" => v.feedback = value,
                "op2_level" => v.ops[1].level = value,
                "op3_level" => v.ops[2].level = value,
                "op4_level" => v.ops[3].level = value,
                "ratio2" => v.ops[1].ratio = value,
                "decay" => {
                    v.ops[0].env.decay_s = value;
                    v.ops[0].env.sustain = if value > 2.5 { 0.45 } else { 0.12 };
                    v.ops[1].env.decay_s = value * 0.45;
                }
                _ => {}
            }
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        let mut mono = 0.0;
        for (i, v) in self.voices.iter_mut().enumerate() {
            self.ages[i] += 1;
            if v.is_active() {
                mono += v.process(sr);
            }
        }
        let out = mono * self.volume * 0.5;
        (out, out)
    }
}

/// Loop propio de 2 s: progresión menor con batería sintetizada,
/// generado en el constructor (sin muestras de terceros).
fn render_loop(sample_rate: f32) -> Vec<f32> {
    let sr = sample_rate;
    let len = (sr * 2.0) as usize;
    let mut buf = vec![0.0f32; len];
    // Acordes por slice de corchea (16 slices): Am F C G.
    let roots = [110.0f32, 87.31, 130.81, 98.0];
    let slice = len / 16;
    let mut drums = DrumSynth::new();
    for (i, slot) in buf.iter_mut().enumerate() {
        let step = i / slice;
        let root = roots[(step / 4) % 4];
        let t = (i % slice) as f32 / sr;
        let env = libm::expf(-t * 7.0);
        let mut x = 0.0;
        for (mult, amp) in [(1.0f32, 0.5f32), (1.5, 0.28), (2.0, 0.34), (2.52, 0.16)] {
            x += libm::sinf(core::f32::consts::TAU * root * mult * t) * amp;
        }
        x *= env;
        if i % slice == 0 {
            match step % 4 {
                0 => drums.trigger_kick(0.9),
                2 => drums.trigger_snare(0.8),
                _ => drums.trigger_hat(0.55, step == 15),
            }
        }
        *slot = (x + drums.process(sr) * 0.8).clamp(-1.0, 1.0);
    }
    buf
}

/// Voz de slice: posición sobre el slice compartido + envolvente.
struct SliceVoice {
    slice: usize,
    pos: f64,
    env: Adsr,
    note: u8,
    held: bool,
    velocity: f32,
    age: u32,
}

/// Sampler: 16 slices, pad o tecla por slice, transposición,
/// filtro ladder y modo one-shot (0) o gate (1).
pub(crate) struct SamplerSynth {
    slices: [Vec<f32>; 16],
    voices: [SliceVoice; 4],
    filter: ZdfLadder,
    transpose: f32,
    cutoff: f32,
    resonance: f32,
    gate_mode: bool,
    decay: f32,
    volume: f32,
}
impl SamplerSynth {
    pub(crate) fn new(sample_rate: f32) -> Self {
        let loop_buf = render_loop(sample_rate);
        let slice_len = loop_buf.len() / 16;
        let slices: [Vec<f32>; 16] =
            core::array::from_fn(|i| loop_buf[i * slice_len..(i + 1) * slice_len].to_vec());
        Self {
            slices,
            voices: core::array::from_fn(|_| SliceVoice {
                slice: 0,
                pos: 0.0,
                env: Adsr::new(0.002, 1.2, 0.0, 0.08),
                note: 0,
                held: false,
                velocity: 0.0,
                age: 0,
            }),
            filter: ZdfLadder::new(),
            transpose: 0.0,
            cutoff: 9_000.0,
            resonance: 0.25,
            gate_mode: false,
            decay: 1.2,
            volume: 0.8,
        }
    }
    fn trigger(&mut self, slice: usize, note: u8, velocity: f32) {
        let idx = self
            .voices
            .iter()
            .position(|v| !v.env.is_active())
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, v)| v.age)
                    .map_or(0, |(i, _)| i)
            });
        let v = &mut self.voices[idx];
        v.slice = slice % 16;
        v.pos = 0.0;
        v.note = note;
        v.held = true;
        v.velocity = velocity;
        v.age = 0;
        v.env = if self.gate_mode {
            Adsr::new(0.002, 0.1, 1.0, 0.06)
        } else {
            Adsr::new(0.002, self.decay, 0.0, 0.08)
        };
        v.env.trigger();
    }
}
impl Synth for SamplerSynth {
    fn note_on(&mut self, note: u8, velocity: f32, _sr: f32) {
        // Teclas desde C2 (36): cada tecla, un slice.
        let slice = usize::from(note.saturating_sub(36)) % 16;
        self.trigger(slice, note, velocity);
    }
    fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.held && v.note == note {
                v.held = false;
                if self.gate_mode {
                    v.env.release();
                }
            }
        }
    }
    fn pad(&mut self, index: usize, velocity: f32, _sr: f32) {
        self.trigger(index % 16, 36 + (index % 16) as u8, velocity);
    }
    fn set(&mut self, id: &str, value: f32) {
        match id {
            "transpose" => self.transpose = value,
            "cutoff" => self.cutoff = value,
            "resonance" => self.resonance = value,
            "mode" => self.gate_mode = value.round() >= 1.0,
            "decay" => self.decay = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        let ratio = f64::from(libm::exp2f(self.transpose / 12.0));
        let mut mono = 0.0;
        for v in &mut self.voices {
            v.age += 1;
            if v.env.is_active() {
                let data = &self.slices[v.slice];
                let i = v.pos as usize;
                let sample = if i < data.len() {
                    let frac = (v.pos - i as f64) as f32;
                    let a = data[i];
                    let b = data[(i + 1).min(data.len() - 1)];
                    a + (b - a) * frac
                } else {
                    0.0
                };
                v.pos += ratio;
                mono += sample * v.env.process(sr) * v.velocity;
            }
        }
        let filtered = self
            .filter
            .process_lp24(mono, self.cutoff, self.resonance, sr);
        let out = filtered * self.volume * 0.9;
        (out, out)
    }
}
