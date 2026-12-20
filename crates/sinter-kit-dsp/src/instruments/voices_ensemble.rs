//! Conjuntos: string machine (registros violín/viola/cello/bajo,
//! arco lento y ensemble chorus) y tape keys (tres pistas —flautas,
//! cuerdas, coro— con velocidad de cinta, wow y flutter).

use super::{midi_freq, Synth};
use crate::blocks::{Adsr, Chorus, Noise, Oscillator, Wave};
use crate::ZdfLadder;
use core::f32::consts::TAU;

/// Voz de cuerdas: par de sierras desafinadas por registro.
#[derive(Clone)]
struct StringVoice {
    note: u8,
    held: bool,
    velocity: f32,
    oscs: [Oscillator; 4],
    env: Adsr,
    age: u32,
}
impl StringVoice {
    fn new() -> Self {
        Self {
            note: 0,
            held: false,
            velocity: 0.0,
            oscs: core::array::from_fn(|_| Oscillator::new(Wave::Saw)),
            env: Adsr::new(0.45, 0.3, 0.9, 0.6),
            age: 0,
        }
    }
}

/// String machine: 6 voces, registros por octava con mezcla propia,
/// brillo global y ensemble (chorus) estéreo.
pub(crate) struct StringSynth {
    voices: [StringVoice; 6],
    registers: [f32; 4], // violin, viola, cello, bass
    brightness: f32,
    attack: f32,
    ensemble: f32,
    volume: f32,
    filter: ZdfLadder,
    chorus: Chorus,
}
impl StringSynth {
    pub(crate) fn new(sample_rate: f32) -> Self {
        Self {
            voices: core::array::from_fn(|_| StringVoice::new()),
            registers: [0.8, 0.6, 0.5, 0.35],
            brightness: 0.55,
            attack: 0.45,
            ensemble: 0.7,
            volume: 0.7,
            filter: ZdfLadder::new(),
            chorus: Chorus::new(sample_rate),
        }
    }
}
impl Synth for StringSynth {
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
        v.env = Adsr::new(self.attack, 0.3, 0.9, 0.6);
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
            "violin" => self.registers[0] = value,
            "viola" => self.registers[1] = value,
            "cello" => self.registers[2] = value,
            "bass" => self.registers[3] = value,
            "brightness" => self.brightness = value,
            "attack" => self.attack = value,
            "ensemble" => self.ensemble = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        // Octavas por registro: violín +1, viola 0, cello -1, bajo -2.
        const OCTAVES: [f32; 4] = [2.0, 1.0, 0.5, 0.25];
        let norm: f32 = self.registers.iter().sum::<f32>().max(1.0);
        let mut mono = 0.0;
        for v in &mut self.voices {
            if !v.env.is_active() {
                continue;
            }
            v.age += 1;
            let env = v.env.process(sr);
            let base = midi_freq(v.note);
            let mut sum = 0.0;
            for (reg, level) in self.registers.iter().enumerate() {
                if *level <= 0.001 {
                    continue;
                }
                // Desafino fijo por registro (ensemble interno).
                let detune = [1.004, 0.997, 1.002, 0.999][reg];
                v.oscs[reg].freq = base * OCTAVES[reg] * detune;
                sum += v.oscs[reg].process(sr) * level;
            }
            mono += sum / norm * env * v.velocity;
        }
        let cutoff = 600.0 * libm::exp2f(self.brightness * 3.2);
        let filtered = self.filter.process_lp24(mono, cutoff, 0.15, sr);
        let out = filtered * self.volume * 1.15;
        self.chorus.mix = self.ensemble;
        self.chorus.rate_hz = 0.9;
        self.chorus.depth = 0.7;
        self.chorus.process((out, out), sr)
    }
}

/// Voz de cinta: tres pistas sintetizadas por nota (flauta senoidal
/// con soplo, cuerdas sierra filtrada, coro con formantes fijos).
#[derive(Clone)]
struct TapeVoice {
    note: u8,
    held: bool,
    velocity: f32,
    phases: [f32; 3],
    env: Adsr,
    age: u32,
    lp: f32,
}
impl TapeVoice {
    fn new() -> Self {
        Self {
            note: 0,
            held: false,
            velocity: 0.0,
            phases: [0.0; 3],
            env: Adsr::new(0.06, 0.2, 0.9, 0.35),
            age: 0,
            lp: 0.0,
        }
    }
}

/// Tape keys: 6 voces, mezcla de 3 pistas, velocidad de cinta
/// (transpone), wow (0,6 Hz) y flutter (7 Hz) sobre el tono.
pub(crate) struct TapeSynth {
    voices: [TapeVoice; 6],
    tracks: [f32; 3], // flutes, strings, choir
    speed: f32,
    wow: f32,
    flutter: f32,
    tone: f32,
    volume: f32,
    noise: Noise,
    wow_phase: f32,
    flutter_phase: f32,
}
impl Default for TapeSynth {
    fn default() -> Self {
        Self {
            voices: core::array::from_fn(|_| TapeVoice::new()),
            tracks: [0.75, 0.55, 0.4],
            speed: 1.0,
            wow: 0.3,
            flutter: 0.2,
            tone: 0.55,
            volume: 0.72,
            noise: Noise::new(0x7a9e),
            wow_phase: 0.0,
            flutter_phase: 0.0,
        }
    }
}
impl Synth for TapeSynth {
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
        v.env = Adsr::new(0.06, 0.2, 0.9, 0.35);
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
            "flutes" => self.tracks[0] = value,
            "strings" => self.tracks[1] = value,
            "choir" => self.tracks[2] = value,
            "speed" => self.speed = value,
            "wow" => self.wow = value,
            "flutter" => self.flutter = value,
            "tone" => self.tone = value,
            "volume" => self.volume = value,
            _ => {}
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        self.wow_phase = (self.wow_phase + 0.6 / sr).rem_euclid(1.0);
        self.flutter_phase = (self.flutter_phase + 7.0 / sr).rem_euclid(1.0);
        let wobble = 1.0
            + self.wow * 0.006 * libm::sinf(TAU * self.wow_phase)
            + self.flutter * 0.0025 * libm::sinf(TAU * self.flutter_phase);
        let breath = self.noise.process();
        let norm: f32 = self.tracks.iter().sum::<f32>().max(1.0);
        let mut mono = 0.0;
        for v in &mut self.voices {
            if !v.env.is_active() {
                continue;
            }
            v.age += 1;
            let env = v.env.process(sr);
            let freq = midi_freq(v.note) * self.speed * wobble;
            // Flauta: seno + 2º armónico débil + soplo.
            let flute = libm::sinf(TAU * v.phases[0])
                + 0.18 * libm::sinf(TAU * v.phases[0] * 2.0)
                + breath * 0.05;
            // Cuerdas de cinta: sierra suave (armónicos 1/k).
            let mut strings = 0.0;
            for k in 1..=6 {
                strings += libm::sinf(TAU * v.phases[1] * k as f32) / k as f32;
            }
            // Coro: parciales con formantes ~730/1090 Hz (vocal a).
            let mut choir = 0.0;
            for k in 1..=10 {
                let f = freq * k as f32;
                let formant = libm::expf(-((f - 730.0) / 260.0).powi(2))
                    + 0.6 * libm::expf(-((f - 1090.0) / 320.0).powi(2));
                choir += libm::sinf(TAU * v.phases[2] * k as f32) * (0.25 + formant) / k as f32;
            }
            let mix = (flute * self.tracks[0]
                + strings * 0.7 * self.tracks[1]
                + choir * 0.8 * self.tracks[2])
                / norm;
            let coeff = 0.03 + self.tone * self.tone * 0.85;
            v.lp += (mix - v.lp) * coeff;
            mono += v.lp * env * v.velocity;
            for phase in &mut v.phases {
                *phase = (*phase + freq / sr).rem_euclid(1.0);
            }
        }
        let out = mono * self.volume * 0.6;
        (out, out)
    }
}
