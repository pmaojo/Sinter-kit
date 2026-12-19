//! Control de bloque: prepare/reset/notas (fuera del camino caliente).

use super::Block;
use sinter_kit_dsp::{
    AdaaSoftClip, Adsr, Chorus, Compressor, Delay, Drive, Noise, Reverb, Vca, ZdfLadder,
};

impl Block {
    /// Re-prepara a otra frecuencia: recrea los bloques con buffers
    /// dependientes de `sr` (asigna; fuera del hilo de audio).
    pub fn prepare(&mut self, sample_rate: f32, max_block: usize) {
        match self {
            Block::Delay(d) => *d = Delay::new(2.0, sample_rate),
            Block::Reverb(r) => **r = Reverb::new(sample_rate),
            Block::Chorus(c) => *c = Chorus::new(sample_rate),
            Block::External(e) => e.prepare(sample_rate, max_block),
            _ => {}
        }
    }

    pub fn reset(&mut self, sample_rate: f32) {
        match self {
            Block::Osc { osc, note_freq, .. } => {
                osc.reset();
                *note_freq = None;
            }
            Block::Synth {
                osc, filter, env, ..
            } => {
                osc.reset();
                filter.reset();
                *env = Adsr::default();
            }
            Block::Filter(f) => f.iter_mut().for_each(ZdfLadder::reset),
            Block::Vca(v) => *v = [Vca::new(), Vca::new()],
            Block::Env(e) => *e = Adsr::default(),
            Block::Lfo(l) => l.reset_phase(),
            Block::Drive(d) => **d = [Drive::new(), Drive::new()],
            Block::Noise(n) => *n = Noise::new(0x5eed),
            Block::Compressor(c) => *c = Compressor::new(),
            Block::Output(o) => *o = [AdaaSoftClip::default(), AdaaSoftClip::default()],
            Block::External(e) => e.reset(),
            Block::Delay(_) | Block::Reverb(_) | Block::Chorus(_) => self.prepare(sample_rate, 0),
            Block::Gain => {}
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        let freq = 440.0 * 2.0_f32.powf((f32::from(note) - 69.0) / 12.0);
        match self {
            Block::Osc {
                osc,
                note_freq,
                velocity: v,
            } => {
                *note_freq = Some(freq);
                *v = velocity.clamp(0.0, 1.0);
                osc.freq = freq;
                osc.snap_params();
            }
            Block::Synth {
                osc,
                env,
                velocity: v,
                ..
            } => {
                osc.freq = freq;
                osc.snap_params();
                *v = velocity.clamp(0.0, 1.0);
                env.trigger();
            }
            Block::Env(e) => e.trigger(),
            Block::Lfo(l) => l.reset_phase(),
            Block::External(e) => e.note_on(note, velocity),
            _ => {}
        }
    }

    pub fn note_off(&mut self, note: u8) {
        match self {
            // El oscilador modular sigue libre; quien calla es env/VCA.
            Block::Synth { env, .. } => env.release(),
            Block::Env(e) => e.release(),
            Block::External(e) => e.note_off(note),
            _ => {}
        }
    }

    /// Latencia declarada del bloque (oversampling del drive).
    #[must_use]
    pub fn latency(&self) -> usize {
        match self {
            Block::Drive(d) => d[0].latency_samples(),
            _ => 0,
        }
    }

    #[must_use]
    pub fn active(&self) -> bool {
        match self {
            Block::Synth { env, .. } | Block::Env(env) => env.is_active(),
            Block::External(e) => e.active(),
            _ => false,
        }
    }
}
