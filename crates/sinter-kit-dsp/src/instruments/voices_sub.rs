//! Familia sustractiva: poly (8 voces + chorus), mono (glide y
//! legato), Reutiliza `Oscillator` (PolyBLEP), `ZdfLadder`, `Adsr`, `Noise`
//! y `Chorus` existentes.

use super::{midi_freq, Synth};
use crate::blocks::{Adsr, Chorus, Noise, Oscillator, Wave};
use crate::ZdfLadder;
use core::f32::consts::TAU;
/// Voz sustractiva: oscilador (+pulso/sub/ruido) → ladder → ADSR.
#[derive(Clone)]
pub(crate) struct SubVoice {
    pub(crate) osc: Oscillator,
    pub(crate) pulse: Oscillator,
    pub(crate) sub: Oscillator,
    pub(crate) noise: Noise,
    pub(crate) filter: ZdfLadder,
    pub(crate) env: Adsr,
    pub(crate) note: u8,
    pub(crate) held: bool,
    pub(crate) velocity: f32,
    pub(crate) age: u32,
}
impl SubVoice {
    pub(crate) fn new(seed: u32) -> Self {
        Self {
            osc: Oscillator::new(Wave::Saw),
            pulse: Oscillator::new(Wave::Square),
            sub: Oscillator::new(Wave::Sine),
            noise: Noise::new(seed),
            filter: ZdfLadder::new(),
            env: Adsr::default(),
            note: 0,
            held: false,
            velocity: 0.0,
            age: 0,
        }
    }
    pub(crate) fn start(&mut self, note: u8, velocity: f32, freq: f32) {
        self.note = note;
        self.held = true;
        self.velocity = velocity;
        self.age = 0;
        for osc in [&mut self.osc, &mut self.pulse] {
            osc.freq = freq;
            osc.reset();
        }
        self.sub.freq = freq * 0.5;
        self.sub.reset();
        self.env.trigger();
    }
    #[allow(clippy::too_many_arguments)]
    fn tick(
        &mut self,
        sr: f32,
        pulse_mix: f32,
        sub_mix: f32,
        noise_mix: f32,
        cutoff: f32,
        resonance: f32,
        env_amount: f32,
        vibrato: f32,
        lfo: f32,
        base_freq: f32,
    ) -> f32 {
        if !self.env.is_active() {
            return 0.0;
        }
        self.age += 1;
        let env = self.env.process(sr);
        let vib = 1.0 + vibrato * 0.006 * lfo;
        let base = base_freq;
        self.osc.freq = base * vib;
        self.pulse.freq = base * vib;
        self.sub.freq = base * 0.5 * vib;
        let raw = self.osc.process(sr) * (1.0 - pulse_mix * 0.7)
            + self.pulse.process(sr) * pulse_mix * 0.7
            + self.sub.process(sr) * sub_mix * 0.8
            + self.noise.process() * noise_mix * 0.5;
        let cut = cutoff * libm::exp2f(env_amount * env * 2.5);
        self.filter.process_lp24(raw, cut, resonance, sr) * env * self.velocity
    }
}
/// Parámetros compartidos poly/mono.
#[derive(Clone, Copy)]
pub(crate) struct SubParams {
    pub(crate) pulse_mix: f32,
    pub(crate) sub: f32,
    pub(crate) noise: f32,
    pub(crate) cutoff: f32,
    pub(crate) resonance: f32,
    pub(crate) env_amount: f32,
    pub(crate) attack: f32,
    pub(crate) decay: f32,
    pub(crate) sustain: f32,
    pub(crate) release: f32,
    pub(crate) vibrato: f32,
    pub(crate) volume: f32,
}
impl Default for SubParams {
    fn default() -> Self {
        Self {
            pulse_mix: 0.35,
            sub: 0.3,
            noise: 0.05,
            cutoff: 2_400.0,
            resonance: 0.35,
            env_amount: 0.5,
            attack: 0.01,
            decay: 0.8,
            sustain: 0.55,
            release: 0.5,
            vibrato: 0.15,
            volume: 0.7,
        }
    }
}
impl SubParams {
    pub(crate) fn set(&mut self, id: &str, v: f32) -> bool {
        match id {
            "pulse_mix" => self.pulse_mix = v,
            "sub" => self.sub = v,
            "noise" => self.noise = v,
            "cutoff" => self.cutoff = v,
            "resonance" => self.resonance = v,
            "env_amount" => self.env_amount = v,
            "attack" => self.attack = v,
            "decay" => self.decay = v,
            "sustain" => self.sustain = v,
            "release" => self.release = v,
            "vibrato" => self.vibrato = v,
            "volume" => self.volume = v,
            _ => return false,
        }
        true
    }
    pub(crate) fn apply_env(&self, env: &mut Adsr) {
        env.attack_s = self.attack;
        env.decay_s = self.decay;
        env.sustain = self.sustain;
        env.release_s = self.release;
    }
    pub(crate) fn tick_voice(
        &self,
        voice: &mut SubVoice,
        sr: f32,
        lfo: f32,
        base_freq: f32,
    ) -> f32 {
        voice.tick(
            sr,
            self.pulse_mix,
            self.sub,
            self.noise,
            self.cutoff,
            self.resonance,
            self.env_amount,
            self.vibrato,
            lfo,
            base_freq,
        )
    }
}
/// Poly synth: 8 voces sustractivas con robo de la más antigua,
/// vibrato común y chorus estéreo de salida.
pub(crate) struct PolySynth {
    voices: [SubVoice; 8],
    params: SubParams,
    chorus_mix: f32,
    chorus: Option<Chorus>,
    lfo_phase: f32,
}
impl Default for PolySynth {
    fn default() -> Self {
        Self {
            voices: core::array::from_fn(|i| SubVoice::new(0x1000 + i as u32 * 7919)),
            params: SubParams::default(),
            chorus_mix: 0.4,
            chorus: None,
            lfo_phase: 0.0,
        }
    }
}
impl Synth for PolySynth {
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
        self.params.apply_env(&mut self.voices[idx].env);
        self.voices[idx].start(note, velocity, midi_freq(note));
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
        if id == "chorus" {
            self.chorus_mix = value;
        } else {
            self.params.set(id, value);
        }
    }
    fn process(&mut self, sr: f32) -> (f32, f32) {
        self.lfo_phase = (self.lfo_phase + 5.2 / sr).rem_euclid(1.0);
        let lfo = libm::sinf(TAU * self.lfo_phase);
        let mut mono = 0.0;
        for v in &mut self.voices {
            let base = midi_freq(v.note);
            mono += self.params.tick_voice(v, sr, lfo, base);
        }
        let out = mono * self.params.volume * 0.68;
        let chorus = self.chorus.get_or_insert_with(|| Chorus::new(sr));
        chorus.mix = self.chorus_mix;
        chorus.rate_hz = 0.6;
        chorus.process((out, out), sr)
    }
}
