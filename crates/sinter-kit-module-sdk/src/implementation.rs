use crate::descriptor::ModuleDescriptor;
use crate::params::ParamValue;
use core::mem::MaybeUninit;
use sinter_kit_synth_api::StereoFrame;

/// Fixed-capacity slice-backed event sink passed by the runtime to [`EventModule`].
pub struct EventSink<'a, E> {
    buf: &'a mut [MaybeUninit<E>],
    len: usize,
    dropped: usize,
}

impl<'a, E: Copy> EventSink<'a, E> {
    #[must_use]
    pub fn new(buf: &'a mut [MaybeUninit<E>]) -> Self {
        Self {
            buf,
            len: 0,
            dropped: 0,
        }
    }

    pub fn push(&mut self, event: E) -> bool {
        if self.len < self.buf.len() {
            self.buf[self.len].write(event);
            self.len += 1;
            true
        } else {
            self.dropped += 1;
            false
        }
    }

    #[must_use]
    pub fn as_slice(&self) -> &[E] {
        // SAFETY: `self.buf[..self.len]` has been initialized by `MaybeUninit::write` in `push`,
        // and `MaybeUninit<E>` has the same layout and alignment as `E`.
        unsafe { core::slice::from_raw_parts(self.buf.as_ptr().cast::<E>(), self.len) }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub const fn dropped(&self) -> usize {
        self.dropped
    }
}

/// Base contract shared by every concrete module implementation (`no_std` + `no_alloc`).
pub trait ModuleCore {
    type State;
    const DESCRIPTOR: ModuleDescriptor;

    /// Constructs the initial `State` for `sample_rate` (placed into a static arena by the runtime).
    fn create(sample_rate: f32) -> Self::State;

    /// Updates a parameter by descriptor index.
    fn set_param(state: &mut Self::State, param_idx: u16, value: ParamValue);
}

/// Capability contract for control/domain/sequencer modules that emit timestamped events.
pub trait EventModule: ModuleCore {
    type Command: Copy;
    type Event: Copy;

    fn process_events(
        state: &mut Self::State,
        commands: &[(u16, Self::Command)],
        frames: u32,
        out: &mut EventSink<'_, Self::Event>,
    );
}

/// Capability contract for audio-generating modules (synths, samplers, drum engines).
pub trait AudioGeneratorModule: ModuleCore {
    type Event: Copy;

    fn render_audio(state: &mut Self::State, events: &[Self::Event], output: &mut [StereoFrame]);
}

/// Capability contract for in-place stereo audio effects.
pub trait AudioEffectModule: ModuleCore {
    fn process_audio(state: &mut Self::State, buffer: &mut [StereoFrame]);
}
