//! Distorsión: overdrive, saturator (Drive existente con
//! oversampling), distortion, redux (bits + decimación) y lo-fi.

use super::common::{mix2, Biquad, BiquadKind, DelayLine, OnePole};
use crate::Drive;

pub struct DistState {
    drives: [Drive; 2],
    tone_lp: [OnePole; 2],
    pre_hp: [Biquad; 2],
    hold: [f32; 2],
    counter: u32,
    rng: u32,
    wow_line: [DelayLine; 2],
    phase: f32,
    cached: f32,
}
impl DistState {
    pub fn new(sr: f32) -> Self {
        Self {
            drives: [Drive::new(), Drive::new()],
            tone_lp: [OnePole::default(); 2],
            pre_hp: [Biquad::default(); 2],
            hold: [0.0; 2],
            counter: 0,
            rng: 0x2545_f491,
            wow_line: [DelayLine::new(0.05, sr), DelayLine::new(0.05, sr)],
            phase: 0.0,
            cached: f32::NAN,
        }
    }
    fn noise(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn quantize(x: f32, bits: f32) -> f32 {
    let steps = libm::powf(2.0, bits.clamp(1.0, 16.0) - 1.0);
    (x.clamp(-1.0, 1.0) * steps).round() / steps
}

pub fn process(id: &str, s: &mut DistState, v: &[f32], input: (f32, f32), sr: f32) -> (f32, f32) {
    match id {
        "overdrive" => {
            // Saturación asimétrica suave + tono paso-bajo.
            let drive = 1.0 + v[0] * 24.0;
            let cutoff = 800.0 + v[1] * 7200.0;
            let shape = |x: f32| crate::fast_tanh(x * drive + 0.15 * drive * x.abs().min(0.5));
            let wet = (
                s.tone_lp[0].lowpass(shape(input.0), cutoff, sr) * v[2],
                s.tone_lp[1].lowpass(shape(input.1), cutoff, sr) * v[2],
            );
            mix2(input, wet, v[3])
        }
        "saturator" => {
            for d in &mut s.drives {
                d.drive = v[0];
                d.level = v[1];
            }
            let wet = (
                s.drives[0].process(input.0, sr),
                s.drives[1].process(input.1, sr),
            );
            mix2(input, wet, v[2])
        }
        "distortion" => {
            // Pre-énfasis paso-alto + recorte duro + tono.
            if s.cached != 1.0 {
                s.cached = 1.0;
                for b in &mut s.pre_hp {
                    b.set(BiquadKind::HighPass, 120.0, 0.707, 0.0, sr);
                }
            }
            let drive = 1.0 + v[0] * 60.0;
            let cutoff = 600.0 + v[1] * 9400.0;
            let wet = (
                s.tone_lp[0].lowpass(
                    (s.pre_hp[0].process(input.0) * drive).clamp(-1.0, 1.0),
                    cutoff,
                    sr,
                ) * v[2],
                s.tone_lp[1].lowpass(
                    (s.pre_hp[1].process(input.1) * drive).clamp(-1.0, 1.0),
                    cutoff,
                    sr,
                ) * v[2],
            );
            mix2(input, wet, v[3])
        }
        "redux" => {
            let div = v[1].round().clamp(1.0, 64.0) as u32;
            if s.counter.is_multiple_of(div) {
                s.hold = [quantize(input.0, v[0]), quantize(input.1, v[0])];
            }
            s.counter = s.counter.wrapping_add(1);
            mix2(input, (s.hold[0], s.hold[1]), v[2])
        }
        _ => {
            // lofi: wow (retardo modulado) + bits + paso-bajo + ruido.
            s.phase = (s.phase + 0.6 / sr).rem_euclid(1.0);
            let wow = libm::sinf(2.0 * core::f32::consts::PI * s.phase) * v[2] * 0.004 * sr;
            let mut wet = (0.0, 0.0);
            for ch in 0..2 {
                let x = if ch == 0 { input.0 } else { input.1 };
                s.wow_line[ch].write(x);
                let delayed = s.wow_line[ch].read(0.01 * sr + wow);
                let crushed = quantize(delayed, v[3]);
                let y = s.tone_lp[ch].lowpass(crushed, v[0], sr);
                if ch == 0 {
                    wet.0 = y;
                } else {
                    wet.1 = y;
                }
            }
            let noise = s.noise() * v[1] * 0.05;
            mix2(input, (wet.0 + noise, wet.1 + noise), v[4])
        }
    }
}

/// Transferencia normalizada (x: -1..1) o respuesta lo-fi.
pub fn plot_y(id: &str, v: &[f32], x: f32) -> f32 {
    let input = x * 2.0 - 1.0;
    let y = match id {
        "overdrive" => crate::fast_tanh(input * (1.0 + v[0] * 24.0)),
        "saturator" => crate::fast_tanh(input * v[0]),
        "distortion" => (input * (1.0 + v[0] * 60.0)).clamp(-1.0, 1.0),
        "redux" => quantize(input, v[0]),
        _ => {
            let freq = 20.0 * 1000f32.powf(x);
            let d = (freq / v[0]).log2();
            return 0.5 + (-12.0 * d).min(0.0) / 36.0;
        }
    };
    (y + 1.0) / 2.0
}
