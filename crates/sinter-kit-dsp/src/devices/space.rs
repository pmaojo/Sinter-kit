//! Espacio/modulación: delay, reverb y chorus (bloques existentes)
//! y phaser/flanger, auto-pan, vibe, wah, frequency shifter,
//! rotary y stutter.

use super::common::{mix2, Biquad, BiquadKind, DelayLine, PeakEnv};
use crate::{Chorus, Delay, Reverb};

pub struct SpaceState {
    delay: Delay,
    reverb: Box<Reverb>,
    chorus: Chorus,
    lines: [DelayLine; 2],
    allpass: [[Biquad; 4]; 2],
    hilbert: [[Biquad; 2]; 2],
    wah_bp: [Biquad; 2],
    env: PeakEnv,
    phase: f32,
    phase2: f32,
    fb: [f32; 2],
    rotary_speed: [f32; 2],
    stutter_buf: [Vec<f32>; 2],
    stutter_pos: usize,
    stutter_count: usize,
    cached: f32,
}
impl SpaceState {
    pub fn new(sr: f32) -> Self {
        Self {
            delay: Delay::new(2.0, sr),
            reverb: Box::new(Reverb::new(sr)),
            chorus: Chorus::new(sr),
            lines: [DelayLine::new(0.1, sr), DelayLine::new(0.1, sr)],
            allpass: [[Biquad::default(); 4]; 2],
            hilbert: [[Biquad::default(); 2]; 2],
            wah_bp: [Biquad::default(); 2],
            env: PeakEnv::default(),
            phase: 0.0,
            phase2: 0.0,
            fb: [0.0; 2],
            rotary_speed: [0.0; 2],
            stutter_buf: [
                vec![0.0; (0.5 * sr) as usize],
                vec![0.0; (0.5 * sr) as usize],
            ],
            stutter_pos: 0,
            stutter_count: 0,
            cached: f32::NAN,
        }
    }
    fn lfo(&mut self, rate: f32, sr: f32) -> f32 {
        self.phase = (self.phase + rate / sr).rem_euclid(1.0);
        libm::sinf(2.0 * core::f32::consts::PI * self.phase)
    }
}

pub fn process(id: &str, s: &mut SpaceState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    match id {
        "delay" => {
            s.delay.time_s = v[0];
            s.delay.feedback = v[1];
            s.delay.mix = v[2];
            s.delay.damping = v[3];
            s.delay.process(input, sr)
        }
        "reverb" => {
            s.reverb.size = v[0];
            s.reverb.damping = v[1];
            s.reverb.mix = v[2];
            s.reverb.process(input)
        }
        "chorus" => {
            s.chorus.rate_hz = v[0];
            s.chorus.depth = v[1];
            s.chorus.mix = v[2];
            s.chorus.process(input, sr)
        }
        "phaser_flanger" => phaser_flanger(s, v, input, sr),
        "auto_pan" => {
            let lfo = s.lfo(v[0], sr);
            let shaped = if v[2] > 0.5 {
                crate::fast_tanh(lfo * 3.0)
            } else {
                lfo
            };
            let pan = shaped * v[1];
            let mono = (input.0 + input.1) * 0.5;
            let angle = (pan + 1.0) * core::f32::consts::FRAC_PI_4;
            (
                mono * libm::cosf(angle) * 1.414,
                mono * libm::sinf(angle) * 1.414,
            )
        }
        "vibe" => vibe(s, v, input, sr),
        "wah" => {
            let env = s
                .env
                .process(input.0.abs().max(input.1.abs()), 5.0, 120.0, sr);
            let freq = (v[0] * (1.0 + env * v[2] * 3.0)).clamp(100.0, 6000.0);
            let q = 1.0 + v[1] * 9.0;
            for b in &mut s.wah_bp {
                b.set(BiquadKind::BandPass, freq, q, 0.0, sr);
            }
            let wet = (
                s.wah_bp[0].process(input.0) * 2.0,
                s.wah_bp[1].process(input.1) * 2.0,
            );
            mix2(input, wet, v[3])
        }
        "frequency_shifter" => freq_shifter(s, v, input, sr),
        "rotary" => rotary(s, v, input, sr),
        _ => stutter(s, v, input, sr),
    }
}

fn phaser_flanger(s: &mut SpaceState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    let lfo = s.lfo(v[1], sr);
    if v[0] < 0.5 {
        // Phaser: 4 allpass con frecuencia barrida en log.
        let freq = 400.0 * libm::powf(8.0, (lfo * 0.5 + 0.5) * v[2]);
        let mut wet = (0.0, 0.0);
        for ch in 0..2 {
            let mut x = if ch == 0 { input.0 } else { input.1 } + s.fb[ch] * v[3];
            for ap in &mut s.allpass[ch] {
                ap.set(BiquadKind::AllPass, freq, 0.7, 0.0, sr);
                x = ap.process(x);
            }
            s.fb[ch] = x;
            if ch == 0 {
                wet.0 = x;
            } else {
                wet.1 = x;
            }
        }
        mix2(input, wet, v[4])
    } else {
        // Flanger: retardo corto modulado con realimentación.
        let base = 0.003 * sr;
        let depth = 0.0025 * sr * v[2];
        let mut wet = (0.0, 0.0);
        for (ch, line) in s.lines.iter_mut().enumerate() {
            let x = if ch == 0 { input.0 } else { input.1 };
            let delayed = line.read(base + lfo * depth);
            line.write(x + delayed * v[3]);
            if ch == 0 {
                wet.0 = delayed;
            } else {
                wet.1 = delayed;
            }
        }
        mix2(input, wet, v[4])
    }
}

fn vibe(s: &mut SpaceState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    // Uni-vibe: allpass con LFO asimétrico (sube rápido, baja lento).
    s.phase = (s.phase + v[0] / sr).rem_euclid(1.0);
    let tri = if s.phase < 0.35 {
        s.phase / 0.35
    } else {
        1.0 - (s.phase - 0.35) / 0.65
    };
    let freq = 300.0 * libm::powf(10.0, tri * v[1]);
    let mut wet = (0.0, 0.0);
    for (ch, aps) in s.allpass.iter_mut().enumerate() {
        let mut x = if ch == 0 { input.0 } else { input.1 };
        for (i, ap) in aps.iter_mut().enumerate() {
            ap.set(
                BiquadKind::AllPass,
                freq * (1.0 + i as f32 * 0.7),
                0.6,
                0.0,
                sr,
            );
            x = ap.process(x);
        }
        if ch == 0 {
            wet.0 = x;
        } else {
            wet.1 = x;
        }
    }
    if v[2] > 0.5 {
        wet // vibrato: solo la señal modulada
    } else {
        mix2(input, wet, v[3])
    }
}

fn freq_shifter(s: &mut SpaceState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    // SSB: par de Hilbert aproximado con allpass escalonados.
    if s.cached != 1.0 {
        s.cached = 1.0;
        let freqs = [[200.0, 1800.0], [600.0, 5400.0]];
        for ch in 0..2 {
            for i in 0..2 {
                s.hilbert[ch][i].set(BiquadKind::AllPass, freqs[ch][i], 0.7, 0.0, sr);
            }
        }
    }
    s.phase = (s.phase + v[0] / sr).rem_euclid(1.0);
    let angle = 2.0 * core::f32::consts::PI * s.phase;
    let (cos, sin) = (libm::cosf(angle), libm::sinf(angle));
    let mono = (input.0 + input.1) * 0.5 + s.fb[0] * v[2];
    let i0 = s.hilbert[0][0].process(mono);
    let i_sig = s.hilbert[0][1].process(i0);
    let q0 = s.hilbert[1][0].process(mono);
    let q_sig = s.hilbert[1][1].process(q0);
    let shifted = i_sig * cos - q_sig * sin;
    s.fb[0] = shifted;
    mix2(input, (shifted, shifted), v[1])
}

fn rotary(s: &mut SpaceState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    // Bocina rápida + tambor lento con rampa de velocidad (inercia).
    let target = if v[0] > 0.5 { 6.5 } else { 0.8 };
    for (i, speed) in s.rotary_speed.iter_mut().enumerate() {
        let goal = if i == 0 { target } else { target * 0.85 };
        *speed += (goal - *speed) * (0.5 / sr);
    }
    s.phase = (s.phase + s.rotary_speed[0] / sr).rem_euclid(1.0);
    s.phase2 = (s.phase2 + s.rotary_speed[1] / sr).rem_euclid(1.0);
    let mono = (input.0 + input.1) * 0.5;
    let driven = crate::fast_tanh(mono * (1.0 + v[2] * 4.0));
    let horn = libm::sinf(2.0 * core::f32::consts::PI * s.phase);
    let drum = libm::sinf(2.0 * core::f32::consts::PI * s.phase2);
    let pan = horn * v[3] + drum * (1.0 - v[3]);
    let am = 0.75 + 0.25 * horn;
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * core::f32::consts::FRAC_PI_4;
    let wet = (
        driven * am * libm::cosf(angle) * 1.414,
        driven * am * libm::sinf(angle) * 1.414,
    );
    mix2(input, wet, v[1])
}

fn stutter(s: &mut SpaceState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    // Captura una rebanada y la repite `repeats` veces con decaimiento.
    let slice = ((v[0] * 0.001 * sr) as usize).clamp(64, s.stutter_buf[0].len());
    let repeats = v[1].round().clamp(1.0, 16.0) as usize;
    let cycle = slice * (repeats + 1);
    let pos_in_cycle = s.stutter_count % cycle;
    let repeat_idx = pos_in_cycle / slice;
    let idx = pos_in_cycle % slice;
    let wet = if repeat_idx == 0 {
        s.stutter_buf[0][idx] = input.0;
        s.stutter_buf[1][idx] = input.1;
        input
    } else {
        let decay = libm::powf(1.0 - v[2], repeat_idx as f32);
        // Fade corto en los bordes de la rebanada: sin clics.
        let fade = (idx.min(slice - idx) as f32 / 64.0).min(1.0);
        (
            s.stutter_buf[0][idx] * decay * fade,
            s.stutter_buf[1][idx] * decay * fade,
        )
    };
    s.stutter_count = s.stutter_count.wrapping_add(1);
    s.stutter_pos = idx;
    mix2(input, wet, v[3])
}

/// Ecos / LFO / respuesta normalizados para el panel.
pub fn plot_y(id: &str, v: &[f32], x: f32) -> f32 {
    match id {
        "delay" => {
            let echoes = (x * 8.0).floor();
            let frac = x * 8.0 - echoes;
            if frac < 0.12 {
                libm::powf(v[1], echoes) * v[2] * 2.0
            } else {
                0.02
            }
        }
        "reverb" => libm::expf(-x * (3.0 - v[0] * 2.2)) * v[2] * 2.5,
        "stutter" => {
            let slice = 1.0 / (v[1] + 1.0);
            let idx = (x / slice).floor();
            if x % slice < slice * 0.8 {
                libm::powf(1.0 - v[2], idx) * 0.9
            } else {
                0.05
            }
        }
        "wah" => {
            let freq = 20.0 * 1000f32.powf(x);
            let d = libm::log2f(freq / v[0]);
            0.3 + 0.6 * libm::expf(-d * d * (1.0 + v[1] * 4.0))
        }
        "auto_pan" | "rotary" => 0.5 + 0.45 * libm::sinf(x * 4.0 * core::f32::consts::PI),
        _ => 0.5 + 0.4 * libm::sinf(x * 2.0 * core::f32::consts::PI),
    }
}
