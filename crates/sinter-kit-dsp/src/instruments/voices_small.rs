//! Instrumentos pequeños de pad: pocket (oscilador → ladder →
//! envolvente) y wave shaper (dos osciladores desafinados →
//! conformado tanh/fold con mezcla y tono).

use super::voices_sub::{SubParams, SubVoice};
use super::{midi_freq, Synth};
use crate::blocks::{Adsr, Oscillator, Wave};
use crate::ZdfLadder;
use core::f32::consts::TAU;

fn wave_of(v: f32) -> Wave {
    match v.round() as i32 {
        1 => Wave::Square,
        2 => Wave::Triangle,
        3 => Wave::Sine,
        _ => Wave::Saw,
    }
}

/// Pocket synth: oscilador → ladder → envolvente puerta fija.
pub(crate) struct PocketSynth {
    osc: Oscillator,
    filter: ZdfLadder,
    env: Adsr,
    cutoff: f32,
    resonance: f32,
    volume: f32,
    velocity: f32,
}
impl Default for PocketSynth {
    fn default() -> Self {
        Self {
            osc: Oscillator::new(Wave::Saw),
            filter: ZdfLadder::new(),
            env: Adsr::new(0.004, 0.25, 0.75, 0.12),
            cutoff: 2_800.0,
            resonance: 0.3,
            volume: 0.75,
            velocity: 0.0,
        }
    }
}
impl Synth for PocketSynth {
    fn note_on(&mut self, note: u8, velocity: f32, _sr: f32) {
        self.osc.freq = midi_freq(note);
        self.osc.reset();
        self.velocity = velocity;
        self.env.trigger();
    }
    fn note_off(&mut self, _note: u8) {
        self.env.release();
    }
    fn pad(&mut self, _index: usize, velocity: f32, sr: f32) {
        self.note_on(60, velocity, sr);
    }
    fn set(&mut self, id: &str, value: f32) {
        match id {
            "wave" => self.osc.wave = wave_of(value),
            "cutoff" => self.cutoff = value,
            "resonance" => self.resonance = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        let env = self.env.process(sr);
        let raw = self.osc.process(sr);
        let out = self
            .filter
            .process_lp24(raw, self.cutoff, self.resonance, sr)
            * env
            * self.velocity
            * self.volume;
        (out, out)
    }
}

/// Wave shaper synth: dos osciladores desafinados conformados
/// (tanh + fold) con mezcla seco/conformado y tono.
pub(crate) struct WaveShaperSynth {
    osc_a: Oscillator,
    osc_b: Oscillator,
    env: Adsr,
    drive: f32,
    tone: f32,
    detune_ct: f32,
    mix: f32,
    volume: f32,
    velocity: f32,
    note: u8,
    lp: f32,
}
impl Default for WaveShaperSynth {
    fn default() -> Self {
        Self {
            osc_a: Oscillator::new(Wave::Saw),
            osc_b: Oscillator::new(Wave::Saw),
            env: Adsr::new(0.005, 0.4, 0.7, 0.2),
            drive: 0.45,
            tone: 0.6,
            detune_ct: 9.0,
            mix: 0.65,
            volume: 0.72,
            velocity: 0.0,
            note: 60,
            lp: 0.0,
        }
    }
}
impl Synth for WaveShaperSynth {
    fn note_on(&mut self, note: u8, velocity: f32, _sr: f32) {
        self.note = note;
        self.velocity = velocity;
        self.osc_a.freq = midi_freq(note);
        self.osc_a.reset();
        self.osc_b.reset();
        self.env.trigger();
    }
    fn note_off(&mut self, _note: u8) {
        self.env.release();
    }
    fn pad(&mut self, _index: usize, velocity: f32, sr: f32) {
        self.note_on(57, velocity, sr);
    }
    fn set(&mut self, id: &str, value: f32) {
        match id {
            "wave" => {
                self.osc_a.wave = wave_of(value);
                self.osc_b.wave = wave_of(value);
            }
            "drive" => self.drive = value,
            "tone" => self.tone = value,
            "detune" => self.detune_ct = value,
            "mix" => self.mix = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        let env = self.env.process(sr);
        let base = midi_freq(self.note);
        self.osc_a.freq = base;
        self.osc_b.freq = base * libm::exp2f(self.detune_ct / 1200.0);
        let dry = (self.osc_a.process(sr) + self.osc_b.process(sr)) * 0.5;
        let gain = 1.0 + self.drive * 9.0;
        let shaped =
            libm::tanhf(dry * gain) * 0.8 + libm::sinf(dry * gain * 0.9) * self.drive * 0.35;
        let mixed = dry * (1.0 - self.mix) + shaped.clamp(-1.0, 1.0) * self.mix;
        let coeff = 0.02 + self.tone * self.tone * 0.9;
        self.lp += (mixed - self.lp) * coeff;
        let out = self.lp * env * self.velocity * self.volume;
        (out, out)
    }
}

/// Mono synth: una voz, glide entre notas y legato (la envolvente
/// solo redispara si no había nota sostenida).
pub(crate) struct MonoSynth {
    voice: SubVoice,
    params: SubParams,
    glide_s: f32,
    freq: f32,
    target: f32,
    held: [u8; 8],
    held_len: usize,
    lfo_phase: f32,
}
impl Default for MonoSynth {
    fn default() -> Self {
        let params = SubParams {
            pulse_mix: 0.0,
            ..SubParams::default()
        };
        Self {
            voice: SubVoice::new(0xbeef),
            params,
            glide_s: 0.06,
            freq: 440.0,
            target: 440.0,
            held: [0; 8],
            held_len: 0,
            lfo_phase: 0.0,
        }
    }
}
impl Synth for MonoSynth {
    fn note_on(&mut self, note: u8, velocity: f32, _sr: f32) {
        let legato = self.held_len > 0 && self.voice.env.is_active();
        if self.held_len < self.held.len() {
            self.held[self.held_len] = note;
            self.held_len += 1;
        }
        self.target = midi_freq(note);
        if legato {
            self.voice.note = note;
            self.voice.velocity = velocity;
        } else {
            self.freq = self.target;
            self.params.apply_env(&mut self.voice.env);
            self.voice.start(note, velocity, self.target);
        }
    }
    fn note_off(&mut self, note: u8) {
        let mut kept = 0;
        for i in 0..self.held_len {
            if self.held[i] != note {
                self.held[kept] = self.held[i];
                kept += 1;
            }
        }
        self.held_len = kept;
        if kept > 0 {
            let last = self.held[kept - 1];
            self.voice.note = last;
            self.target = midi_freq(last);
        } else {
            self.voice.held = false;
            self.voice.env.release();
        }
    }
    fn set(&mut self, id: &str, value: f32) {
        match id {
            "wave" => {
                self.voice.osc.wave = wave_of(value);
                self.params.pulse_mix = 0.0;
            }
            "glide" => self.glide_s = value,
            _ => {
                self.params.set(id, value);
            }
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        // Glide exponencial hacia la nota destino (portamento).
        let coeff = if self.glide_s > 0.001 {
            1.0 - libm::expf(-1.0 / (self.glide_s * sr))
        } else {
            1.0
        };
        self.freq += (self.target - self.freq) * coeff;
        self.lfo_phase = (self.lfo_phase + 5.5 / sr).rem_euclid(1.0);
        let lfo = libm::sinf(TAU * self.lfo_phase);
        let out = self.params.tick_voice(&mut self.voice, sr, lfo, self.freq);
        let out = out * self.params.volume * 1.15;
        (out, out)
    }
}
