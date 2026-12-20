//! Teclas modeladas: piano eléctrico de tine (par FM + campana +
//! trémolo estéreo) y órgano de ruedas fónicas (9 drawbars,
//! percusión, click de tecla, drive y altavoz rotativo).

use super::{midi_freq, Synth};
use crate::blocks::{Adsr, Noise};
use core::f32::consts::TAU;

/// Voz de tine: modulador que decae rápido (bark según velocidad),
/// portadora larga y parcial de campana aguda.
#[derive(Clone, Copy)]
struct TineVoice {
    note: u8,
    held: bool,
    velocity: f32,
    phase: f32,
    mod_phase: f32,
    bell_phase: f32,
    env: Adsr,
    age: u32,
}
impl TineVoice {
    fn new() -> Self {
        Self {
            note: 0,
            held: false,
            velocity: 0.0,
            phase: 0.0,
            mod_phase: 0.0,
            bell_phase: 0.0,
            env: Adsr::new(0.002, 2.8, 0.0, 0.25),
            age: 0,
        }
    }
}

/// Piano eléctrico polifónico (6 voces).
pub(crate) struct EpSynth {
    voices: [TineVoice; 6],
    bark: f32,
    bell: f32,
    drive: f32,
    tremolo_rate: f32,
    tremolo_depth: f32,
    decay: f32,
    tone: f32,
    volume: f32,
    tremolo_phase: f32,
    lp: f32,
}
impl Default for EpSynth {
    fn default() -> Self {
        Self {
            voices: [TineVoice::new(); 6],
            bark: 0.5,
            bell: 0.45,
            drive: 0.25,
            tremolo_rate: 4.5,
            tremolo_depth: 0.35,
            decay: 2.8,
            tone: 0.6,
            volume: 0.75,
            tremolo_phase: 0.0,
            lp: 0.0,
        }
    }
}
impl Synth for EpSynth {
    fn note_on(&mut self, note: u8, velocity: f32, _sr: f32) {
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
        v.note = note;
        v.held = true;
        v.velocity = velocity;
        v.phase = 0.0;
        v.mod_phase = 0.0;
        v.bell_phase = 0.0;
        v.age = 0;
        v.env = Adsr::new(0.002, self.decay, 0.0, 0.25);
        v.env.trigger();
    }
    fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.held && v.note == note {
                v.held = false;
                v.env.release();
            }
        }
    }
    fn set(&mut self, id: &str, value: f32) {
        match id {
            "bark" => self.bark = value,
            "bell" => self.bell = value,
            "drive" => self.drive = value,
            "tremolo_rate" => self.tremolo_rate = value,
            "tremolo_depth" => self.tremolo_depth = value,
            "decay" => self.decay = value,
            "tone" => self.tone = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        let mut mono = 0.0;
        for v in &mut self.voices {
            if !v.env.is_active() {
                continue;
            }
            v.age += 1;
            let env = v.env.process(sr);
            let freq = midi_freq(v.note);
            let t = v.age as f32 / sr;
            // Bark: índice FM inicial alto que cae en ~120 ms.
            let index = self.bark * v.velocity * 4.5 * libm::expf(-t * 9.0);
            let modulator = libm::sinf(TAU * v.mod_phase) * index;
            let carrier = libm::sinf(TAU * v.phase + modulator);
            let bell = libm::sinf(TAU * v.bell_phase) * self.bell * 0.35 * libm::expf(-t * 6.0);
            mono += (carrier + bell) * env * v.velocity;
            v.phase = (v.phase + freq / sr).rem_euclid(1.0);
            v.mod_phase = (v.mod_phase + freq * 2.0 / sr).rem_euclid(1.0);
            v.bell_phase = (v.bell_phase + freq * 5.4 / sr).rem_euclid(1.0);
        }
        let driven = libm::tanhf(mono * (1.0 + self.drive * 2.5)) * 0.75;
        let coeff = 0.05 + self.tone * self.tone * 0.9;
        self.lp += (driven - self.lp) * coeff;
        self.tremolo_phase = (self.tremolo_phase + self.tremolo_rate / sr).rem_euclid(1.0);
        let lfo = libm::sinf(TAU * self.tremolo_phase);
        let depth = self.tremolo_depth * 0.5;
        let out = self.lp * self.volume * 0.8;
        (out * (1.0 + depth * lfo), out * (1.0 - depth * lfo))
    }
}

/// Ratios de los 9 drawbars: 16', 5⅓', 8', 4', 2⅔', 2', 1⅗', 1⅓', 1'.
const DRAWBAR_RATIOS: [f32; 9] = [0.5, 1.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0];

#[derive(Clone, Copy)]
struct OrganVoice {
    note: u8,
    held: bool,
    velocity: f32,
    phases: [f32; 9],
    env: Adsr,
    perc_env: f32,
    age: u32,
}
impl OrganVoice {
    fn new() -> Self {
        Self {
            note: 0,
            held: false,
            velocity: 0.0,
            phases: [0.0; 9],
            env: Adsr::new(0.004, 0.05, 1.0, 0.06),
            perc_env: 0.0,
            age: 0,
        }
    }
}

/// Órgano de ruedas fónicas: 8 voces × 9 senos, percusión de
/// armónico que decae, click, drive y rotativo (AM/FM estéreo).
pub(crate) struct OrganSynth {
    voices: [OrganVoice; 8],
    drawbars: [f32; 9],
    percussion: f32,
    click: f32,
    drive: f32,
    rotary: f32,
    volume: f32,
    noise: Noise,
    click_env: f32,
    rotary_phase: f32,
    rotary_speed: f32,
}
impl Default for OrganSynth {
    fn default() -> Self {
        Self {
            voices: [OrganVoice::new(); 8],
            drawbars: [0.75, 0.35, 0.9, 0.65, 0.25, 0.4, 0.0, 0.15, 0.2],
            percussion: 0.4,
            click: 0.3,
            drive: 0.2,
            rotary: 1.0,
            volume: 0.7,
            noise: Noise::new(0xc11c),
            click_env: 0.0,
            rotary_phase: 0.0,
            rotary_speed: 0.0,
        }
    }
}
impl Synth for OrganSynth {
    fn note_on(&mut self, note: u8, velocity: f32, _sr: f32) {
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
        v.note = note;
        v.held = true;
        v.velocity = velocity;
        v.age = 0;
        v.perc_env = 1.0;
        v.env = Adsr::new(0.004, 0.05, 1.0, 0.06);
        v.env.trigger();
        self.click_env = 1.0;
    }
    fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.held && v.note == note {
                v.held = false;
                v.env.release();
            }
        }
        self.click_env = self.click_env.max(0.5);
    }
    fn set(&mut self, id: &str, value: f32) {
        if let Some(rest) = id.strip_prefix("drawbar") {
            if let Ok(n) = rest.parse::<usize>() {
                if (1..=9).contains(&n) {
                    self.drawbars[n - 1] = value;
                }
            }
            return;
        }
        match id {
            "percussion" => self.percussion = value,
            "click" => self.click = value,
            "drive" => self.drive = value,
            "rotary" => self.rotary = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        let norm: f32 = self.drawbars.iter().sum::<f32>().max(1.0);
        let mut mono = 0.0;
        for v in &mut self.voices {
            if !v.env.is_active() {
                continue;
            }
            v.age += 1;
            let env = v.env.process(sr);
            let freq = midi_freq(v.note);
            let mut sum = 0.0;
            for (i, ratio) in DRAWBAR_RATIOS.iter().enumerate() {
                let f = freq * ratio;
                if f < sr * 0.48 {
                    sum += libm::sinf(TAU * v.phases[i]) * self.drawbars[i];
                    v.phases[i] = (v.phases[i] + f / sr).rem_euclid(1.0);
                }
            }
            // Percusión: armónico 4' extra con caída rápida.
            let perc = libm::sinf(TAU * v.phases[3]) * self.percussion * v.perc_env;
            v.perc_env *= libm::expf(-1.0 / (0.18 * sr));
            mono += (sum / norm + perc * 0.5) * env * v.velocity;
        }
        let click = self.noise.process() * self.click * self.click_env * 0.25;
        self.click_env *= libm::expf(-1.0 / (0.012 * sr));
        let driven = libm::tanhf((mono + click) * (1.0 + self.drive * 3.0));
        // Rotativo: velocidad con inercia (slow/fast), AM estéreo.
        let target = match self.rotary.round() as i32 {
            1 => 0.8,
            2 => 6.5,
            _ => 0.0,
        };
        self.rotary_speed += (target - self.rotary_speed) / (1.2 * sr);
        self.rotary_phase = (self.rotary_phase + self.rotary_speed / sr).rem_euclid(1.0);
        let lfo = libm::sinf(TAU * self.rotary_phase);
        let depth = if self.rotary_speed > 0.05 { 0.28 } else { 0.0 };
        let out = driven * self.volume * 0.85;
        (out * (1.0 + depth * lfo), out * (1.0 - depth * lfo))
    }
}
