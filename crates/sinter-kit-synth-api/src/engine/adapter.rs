use super::contract::SynthEngine;
use super::frame::{AudioInstrument, StereoFrame};

const ADAPTER_CHUNK_FRAMES: usize = 128;

/// Adaptador sin asignaciones en heap que expone cualquier [`SynthEngine`] como
/// [`AudioInstrument`] usando un búfer de trabajo en pila por trozos de 128 frames.
#[cfg(feature = "std")]
#[derive(Debug)]
pub struct SynthEngineAdapter<E> {
    engine: E,
    sample_rate: f32,
}

#[cfg(feature = "std")]
impl<E: SynthEngine> SynthEngineAdapter<E> {
    /// Tamaño de trozo en pila.
    pub const CHUNK_FRAMES: usize = ADAPTER_CHUNK_FRAMES;

    /// Envuelve y prepara `engine` para operar a `sample_rate` Hz.
    #[must_use]
    pub fn new(mut engine: E, sample_rate: f32) -> Self {
        engine.prepare(sample_rate, ADAPTER_CHUNK_FRAMES);
        Self {
            engine,
            sample_rate,
        }
    }

    /// Acceso inmutable al motor subyacente.
    #[must_use]
    pub const fn engine(&self) -> &E {
        &self.engine
    }

    /// Acceso mutable al motor subyacente.
    pub const fn engine_mut(&mut self) -> &mut E {
        &mut self.engine
    }
}

#[cfg(feature = "std")]
impl<E: SynthEngine> AudioInstrument for SynthEngineAdapter<E> {
    fn note_on(&mut self, note: u8, velocity: u8) {
        let vel_norm = f32::from(velocity.min(127)) / 127.0;
        self.engine.note_on(note, vel_norm);
    }

    fn note_off(&mut self, note: u8) {
        self.engine.note_off(note);
    }

    fn process(&mut self, output: &mut [StereoFrame]) {
        let mut buf_l = [0.0_f32; ADAPTER_CHUNK_FRAMES];
        let mut buf_r = [0.0_f32; ADAPTER_CHUNK_FRAMES];
        for chunk in output.chunks_mut(ADAPTER_CHUNK_FRAMES) {
            let n = chunk.len();
            buf_l[..n].fill(0.0);
            buf_r[..n].fill(0.0);
            self.engine
                .process_block(&mut buf_l[..n], &mut buf_r[..n], &[], self.sample_rate);
            for (frame, (&l, &r)) in chunk
                .iter_mut()
                .zip(buf_l[..n].iter().zip(buf_r[..n].iter()))
            {
                *frame = StereoFrame::new(l, r);
            }
        }
    }
}
