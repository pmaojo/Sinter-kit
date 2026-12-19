//! Estado y proceso por muestra de cada bloque (ver `super`).

use super::{lfo_wave, wave, BlockKind, ExternalNode};
use sinter_kit_dsp::{
    AdaaSoftClip, Adsr, Chorus, Compressor, Delay, Drive, Noise, Oscillator, OversampleFactor,
    Reverb, Vca, Wave, ZdfLadder,
};
use sinter_kit_synth_api::Lfo;

/// Estado DSP de un nodo. `process` no asigna: todo buffer vive aquí.
pub enum Block {
    Osc {
        osc: Oscillator,
        note_freq: Option<f32>,
        velocity: f32,
    },
    Synth {
        osc: Oscillator,
        filter: ZdfLadder,
        env: Adsr,
        velocity: f32,
    },
    Filter([ZdfLadder; 2]),
    Vca([Vca; 2]),
    Env(Adsr),
    Lfo(Lfo),
    Delay(Delay),
    Reverb(Box<Reverb>),
    Drive(Box<[Drive; 2]>),
    Noise(Noise),
    Gain,
    Chorus(Chorus),
    Compressor(Compressor),
    Output([AdaaSoftClip; 2]),
    External(Box<dyn ExternalNode>),
}

impl Block {
    pub fn new(kind: BlockKind, sample_rate: f32) -> Block {
        match kind {
            BlockKind::Osc => Block::Osc {
                osc: Oscillator::new(Wave::Saw),
                note_freq: None,
                velocity: 1.0,
            },
            BlockKind::Synth => Block::Synth {
                osc: Oscillator::new(Wave::Saw),
                filter: ZdfLadder::new(),
                env: Adsr::default(),
                velocity: 1.0,
            },
            BlockKind::Filter => Block::Filter([ZdfLadder::new(), ZdfLadder::new()]),
            BlockKind::Vca => Block::Vca([Vca::new(), Vca::new()]),
            BlockKind::Env => Block::Env(Adsr::default()),
            BlockKind::Lfo => Block::Lfo(Lfo::default()),
            BlockKind::Delay => Block::Delay(Delay::new(2.0, sample_rate)),
            BlockKind::Reverb => Block::Reverb(Box::new(Reverb::new(sample_rate))),
            BlockKind::Drive => Block::Drive(Box::new([Drive::new(), Drive::new()])),
            BlockKind::Noise => Block::Noise(Noise::new(0x5eed)),
            BlockKind::Gain => Block::Gain,
            BlockKind::Chorus => Block::Chorus(Chorus::new(sample_rate)),
            BlockKind::Compressor => Block::Compressor(Compressor::new()),
            BlockKind::Output => Block::Output([AdaaSoftClip::default(), AdaaSoftClip::default()]),
            BlockKind::External => unreachable!("external se construye con su caja"),
        }
    }
}

mod control;

impl Block {
    /// Procesa in-place la suma de entradas. `p` son los parámetros ya
    /// suavizados en orden de `specs` (externos: orden declarado).
    /// `has_input`: env/LFO sin entrada emiten su señal de control;
    /// con entrada la aplican sobre el audio (VCA/tremolo).
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], p: &[f32], sr: f32, has_input: bool) {
        match self {
            Block::Osc {
                osc,
                note_freq,
                velocity,
            } => {
                osc.wave = wave(p[1]);
                osc.freq = note_freq.unwrap_or(p[0]);
                osc.pulse_width = p[3];
                let level = p[2] * *velocity;
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    let s = osc.process(sr) * level;
                    *a += s;
                    *b += s;
                }
            }
            Block::Synth {
                osc,
                filter,
                env,
                velocity,
            } => {
                osc.wave = wave(p[2]);
                env.attack_s = p[4];
                env.decay_s = p[5];
                env.sustain = p[6];
                env.release_s = p[7];
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    let s = filter.process_lp24(osc.process(sr), p[0], p[1], sr)
                        * env.process(sr)
                        * p[3]
                        * *velocity;
                    *a += s;
                    *b += s;
                }
            }
            Block::Filter(f) => {
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    *a = f[0].process_lp24(*a, p[0], p[1], sr) * p[2];
                    *b = f[1].process_lp24(*b, p[0], p[1], sr) * p[2];
                }
            }
            Block::Vca(v) => {
                v[0].target = p[0];
                v[1].target = p[0];
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    *a = v[0].process(*a);
                    *b = v[1].process(*b);
                }
            }
            Block::Env(e) => {
                e.attack_s = p[0];
                e.decay_s = p[1];
                e.sustain = p[2];
                e.release_s = p[3];
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    let g = e.process(sr) * p[4];
                    if has_input {
                        *a *= g;
                        *b *= g;
                    } else {
                        *a = g;
                        *b = g;
                    }
                }
            }
            Block::Lfo(lfo) => {
                lfo.rate_hz = p[0];
                lfo.waveform = lfo_wave(p[2]);
                let dt = 1.0 / sr.max(1.0);
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    if has_input {
                        let g = 1.0 - p[1] + p[1] * lfo.process_unipolar(dt);
                        *a *= g;
                        *b *= g;
                    } else {
                        let s = lfo.process(dt) * p[1];
                        *a = s;
                        *b = s;
                    }
                }
            }
            Block::Delay(d) => {
                d.time_s = p[0];
                d.feedback = p[1];
                d.mix = p[2];
                d.damping = p[3];
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    (*a, *b) = d.process((*a, *b), sr);
                }
            }
            Block::Reverb(rv) => {
                rv.size = p[0];
                rv.damping = p[1];
                rv.mix = p[2];
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    (*a, *b) = rv.process((*a, *b));
                }
            }
            Block::Drive(d) => {
                let factor = match p[2] {
                    x if x < 1.0 => OversampleFactor::Off,
                    x if x < 3.0 => OversampleFactor::X2,
                    x if x < 6.0 => OversampleFactor::X4,
                    _ => OversampleFactor::X8,
                };
                for (i, ch) in d.iter_mut().enumerate() {
                    ch.drive = p[0];
                    ch.level = p[1];
                    ch.set_oversample(factor);
                    let buf = if i == 0 { &mut *l } else { &mut *r };
                    for s in buf.iter_mut() {
                        *s = ch.process(*s, sr);
                    }
                }
            }
            Block::Noise(n) => {
                n.pink_mix = p[1];
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    let s = n.process() * p[0];
                    *a += s;
                    *b += s;
                }
            }
            Block::Gain => {
                for s in l.iter_mut().chain(r.iter_mut()) {
                    *s *= p[0];
                }
            }
            Block::Chorus(c) => {
                c.rate_hz = p[0];
                c.depth = p[1];
                c.mix = p[2];
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    (*a, *b) = c.process((*a, *b), sr);
                }
            }
            Block::Compressor(c) => {
                c.threshold_db = p[0];
                c.ratio = p[1];
                c.makeup_db = p[2];
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    (*a, *b) = c.process((*a, *b), sr);
                }
            }
            Block::Output(o) => {
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    *a = o[0].process(*a, 1.0) * p[0];
                    *b = o[1].process(*b, 1.0) * p[0];
                }
            }
            Block::External(e) => e.process(l, r, p, sr),
        }
    }
}
