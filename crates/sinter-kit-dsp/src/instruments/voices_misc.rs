//! Guitarra pulsada (6 cuerdas Karplus-Strong con palm mute y
//! cuerpo) y batería sintetizada extendida (kick/snare/hat del
//! `DrumSynth` existente + clap, tom, rim y cymbal propios).

use super::{midi_freq, Synth};
use crate::blocks::{DrumSynth, KarplusString, Noise};
use core::f32::consts::TAU;

/// Cuerda con ganancia de apagado (note-off / palm mute).
struct GuitarString {
    string: KarplusString,
    note: u8,
    held: bool,
    gain: f32,
    gain_target: f32,
    age: u32,
}
impl GuitarString {
    fn new() -> Self {
        Self {
            string: KarplusString::new(),
            note: 0,
            held: false,
            gain: 0.0,
            gain_target: 0.0,
            age: 0,
        }
    }
}

/// Guitarra: 6 cuerdas KS; palm mute acorta damping y brillo y
/// apaga con la palma (ganancia que cae), cuerpo = resonancia grave.
pub(crate) struct GuitarSynth {
    strings: [GuitarString; 6],
    brightness: f32,
    decay: f32,
    palm_mute: f32,
    body: f32,
    tone: f32,
    volume: f32,
    body_lp: f32,
    tone_lp: f32,
}
impl Default for GuitarSynth {
    fn default() -> Self {
        Self {
            strings: core::array::from_fn(|_| GuitarString::new()),
            brightness: 0.55,
            decay: 0.7,
            palm_mute: 0.0,
            body: 0.5,
            tone: 0.65,
            volume: 0.8,
            body_lp: 0.0,
            tone_lp: 0.0,
        }
    }
}
impl Synth for GuitarSynth {
    fn note_on(&mut self, note: u8, velocity: f32, sr: f32) {
        let idx = self
            .strings
            .iter()
            .position(|s| !s.held)
            .unwrap_or_else(|| {
                self.strings
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, s)| s.age)
                    .map_or(0, |(i, _)| i)
            });
        let s = &mut self.strings[idx];
        s.note = note;
        s.held = true;
        s.age = 0;
        s.gain = 1.0;
        // Palm mute: la palma sobre el puente mata sustain y agudos.
        s.gain_target = 1.0 - self.palm_mute * 0.55;
        s.string.damping = 0.992 + self.decay * 0.0075 - self.palm_mute * 0.045;
        s.string.brightness = self.brightness * (1.0 - self.palm_mute * 0.7);
        s.string.gain = 0.95;
        s.string.pluck(midi_freq(note), velocity, sr);
    }
    fn note_off(&mut self, note: u8) {
        for s in &mut self.strings {
            if s.held && s.note == note {
                s.held = false;
                s.gain_target = 0.0;
            }
        }
    }
    fn set(&mut self, id: &str, value: f32) {
        match id {
            "brightness" => self.brightness = value,
            "decay" => self.decay = value,
            "palm_mute" => self.palm_mute = value,
            "body" => self.body = value,
            "tone" => self.tone = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        let mut mono = 0.0;
        for s in &mut self.strings {
            s.age += 1;
            // Apagado rápido al soltar; con palm mute la ganancia
            // persigue el objetivo de la palma mientras suena.
            let rate = if s.held { 2.5 } else { 14.0 };
            s.gain += (s.gain_target - s.gain) * (1.0 - libm::expf(-rate / sr));
            if s.gain > 0.0005 || s.held {
                mono += s.string.process() * s.gain;
            }
        }
        // Cuerpo: refuerzo grave resonante mezclado en paralelo.
        self.body_lp += (mono - self.body_lp) * 0.04;
        let with_body = mono + self.body_lp * self.body * 0.9;
        let coeff = 0.04 + self.tone * self.tone * 0.9;
        self.tone_lp += (with_body - self.tone_lp) * coeff;
        let out = self.tone_lp * self.volume * 0.85;
        (out, out)
    }
}

/// Golpe extra del kit (clap/tom/rim/cymbal).
#[derive(Clone, Copy, Default)]
struct ExtraHit {
    level: f32,
    phase: f32,
    time_s: f32,
}

/// Batería: 8 pads — kick, snare, clap, hat cerrado, hat abierto,
/// tom, rim, cymbal. Kick/snare/hat reutilizan `DrumSynth`.
pub(crate) struct DrumKit {
    kit: DrumSynth,
    clap: ExtraHit,
    tom: ExtraHit,
    rim: ExtraHit,
    cymbal: ExtraHit,
    noise: Noise,
    noise_lp: f32,
    tone: f32,
    snap: f32,
    volume: f32,
    tone_lp: f32,
}
impl Default for DrumKit {
    fn default() -> Self {
        Self {
            kit: DrumSynth::new(),
            clap: ExtraHit::default(),
            tom: ExtraHit::default(),
            rim: ExtraHit::default(),
            cymbal: ExtraHit::default(),
            noise: Noise::new(0xd12a),
            noise_lp: 0.0,
            tone: 0.6,
            snap: 0.5,
            volume: 0.8,
            tone_lp: 0.0,
        }
    }
}
impl Synth for DrumKit {
    fn note_on(&mut self, note: u8, velocity: f32, sr: f32) {
        // Mapa tipo GM reducido: 36 kick, 38 snare, 39 clap, 42/46
        // hats, 45 tom, 37 rim, 49 cymbal; resto por pad.
        let pad = match note {
            36 => 0,
            38 => 1,
            39 => 2,
            42 => 3,
            46 => 4,
            45 => 5,
            37 => 6,
            49 => 7,
            n => usize::from(n % 8),
        };
        self.pad(pad, velocity, sr);
    }
    fn note_off(&mut self, _note: u8) {}
    fn pad(&mut self, index: usize, velocity: f32, _sr: f32) {
        match index % 8 {
            0 => self.kit.trigger_kick(velocity),
            1 => self.kit.trigger_snare(velocity),
            2 => {
                self.clap = ExtraHit {
                    level: velocity,
                    phase: 0.0,
                    time_s: 0.0,
                }
            }
            3 => self.kit.trigger_hat(velocity, false),
            4 => self.kit.trigger_hat(velocity, true),
            5 => {
                self.tom = ExtraHit {
                    level: velocity,
                    phase: 0.0,
                    time_s: 0.0,
                }
            }
            6 => {
                self.rim = ExtraHit {
                    level: velocity,
                    phase: 0.0,
                    time_s: 0.0,
                }
            }
            _ => {
                self.cymbal = ExtraHit {
                    level: velocity,
                    phase: 0.0,
                    time_s: 0.0,
                }
            }
        }
    }
    fn set(&mut self, id: &str, value: f32) {
        match id {
            "kick_tune" => self.kit.kick_tune = value,
            "kick_decay" => self.kit.kick_decay_s = value,
            "snare_noise" => self.kit.snare_noise = value,
            "tone" => self.tone = value,
            "snap" => self.snap = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        let mut out = self.kit.process(sr);
        let white = self.noise.process();
        self.noise_lp += (white - self.noise_lp) * 0.18;
        let band = self.noise_lp - white * 0.25;
        let high = white - self.noise_lp;
        if self.clap.level > 0.0001 {
            // Tres ráfagas cortas + cola (palmas).
            let t = self.clap.time_s;
            let bursts = if t < 0.03 {
                (libm::sinf(TAU * t * 90.0) > 0.2) as i32 as f32
            } else {
                1.0
            };
            let env = libm::expf(-t / (0.09 + self.snap * 0.08));
            out += band * bursts * env * self.clap.level * (0.6 + self.snap * 0.7);
            self.clap.time_s += dt;
            if t > 0.7 {
                self.clap.level = 0.0;
            }
        }
        if self.tom.level > 0.0001 {
            let t = self.tom.time_s;
            let freq = 96.0 + 70.0 * libm::expf(-t * 30.0);
            self.tom.phase = (self.tom.phase + freq * dt).rem_euclid(1.0);
            out += libm::sinf(TAU * self.tom.phase) * libm::expf(-t / 0.32) * self.tom.level * 0.8;
            self.tom.time_s += dt;
            if t > 1.2 {
                self.tom.level = 0.0;
            }
        }
        if self.rim.level > 0.0001 {
            let t = self.rim.time_s;
            self.rim.phase = (self.rim.phase + 1_720.0 * dt).rem_euclid(1.0);
            out += (libm::sinf(TAU * self.rim.phase) * 0.6 + high * 0.4)
                * libm::expf(-t / 0.035)
                * self.rim.level
                * (0.5 + self.snap * 0.6);
            self.rim.time_s += dt;
            if t > 0.25 {
                self.rim.level = 0.0;
            }
        }
        if self.cymbal.level > 0.0001 {
            let t = self.cymbal.time_s;
            let mut metal = 0.0;
            for ratio in [1.0f32, 1.34, 1.67, 2.21, 2.99] {
                let f = 4_200.0 * ratio;
                if f < sr * 0.48 {
                    metal += libm::sinf(TAU * self.cymbal.phase * ratio);
                }
            }
            self.cymbal.phase = (self.cymbal.phase + 4_200.0 * dt).rem_euclid(1.0);
            out += (metal * 0.05 + high * 0.35) * libm::expf(-t / 0.9) * self.cymbal.level;
            self.cymbal.time_s += dt;
            if t > 3.0 {
                self.cymbal.level = 0.0;
            }
        }
        let coeff = 0.05 + self.tone * self.tone * 0.92;
        self.tone_lp += (out - self.tone_lp) * coeff;
        let out = self.tone_lp * self.volume * 1.15;
        (out, out)
    }
}
