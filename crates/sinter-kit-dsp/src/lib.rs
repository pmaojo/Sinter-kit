//! `sinter-kit-dsp` — Shared real-time DSP building blocks for audio applications.
//!
//! Provides:
//! - **ZDF/TPT Filters** (Zavalishin Topology-Preserving Transform):
//!   - [`ZdfSvf`]: 2-pole zero-delay feedback state-variable filter (LP, BP, HP, Notch) with
//!     cached `tan()` coefficients.
//!   - [`ZdfLadder`]: 4-pole 24 dB/oct zero-delay feedback ladder filter (Moog / IR3109 / SSM2044
//!     voicings) with Padé `tanh` nonlinear feedback and passband compensation.
//! - **ADAA Waveshapers** (1st-order Antiderivative Anti-Aliasing):
//!   - [`AdaaTanh`]: alias-suppressed hyperbolic tangent saturator.
//!   - [`AdaaSoftClip`]: alias-suppressed algebraic soft clipper.
//!   - [`AdaaAsymTube`]: asymmetric valve / electromagnetic pickup saturator with ADAA.
//! - **Oscillator & Resampling Primitives**:
//!   - [`ComplexRotator`]: recursive complex-phasor oscillator (`sin`/`cos` without per-sample trig).
//!   - [`hermite4`]: 4-point 3rd-order Hermite polynomial interpolation for low-aliasing resampling.
//!   - [`poly_blep`] and [`poly_blamp`]: polynomial band-limited step and ramp discontinuities.
//! - **Analysis** (`std` only, off the audio thread): [`analysis`] measures EBU R128 loudness,
//!   a band spectrum, spectral centroid/tilt and the stereo image of captured buffers.
//! - **Analog Modeling**:
//!   - [`VoiceDrift`]: deterministic per-voice component tolerances (pitch, cutoff, env rate).
//!   - [`fast_tanh`]: rational Padé approximant for `tanh(x)`.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

#[cfg(feature = "std")]
pub mod blocks;
/// Dispositivos de efecto registrados (familia audio-ui): definiciones
/// declarativas + constructor para grafo/host.
#[cfg(feature = "std")]
pub mod devices;
pub mod drift;
pub mod filters;
/// Instrumentos registrados (familia audio-ui): registro, presets
/// propios y voces sobre los bloques existentes.
#[cfg(feature = "std")]
pub mod instruments;
pub mod oversample;
pub mod waveshape;

/// Offline loudness/spectrum analysis (allocates; never call it from the audio thread).
#[cfg(feature = "std")]
pub mod analysis;

#[cfg(feature = "std")]
pub use blocks::{
    AdditiveVoice, Adsr, Chorus, Compressor, Delay, Drive, DrumSynth, FmAlgorithm, FmOperator,
    FmVoice, GranularVoice, KarplusString, Membrane, Noise, Oscillator, PhaseDistortionVoice,
    Reverb, SamplePlayer, SynthVoice, Tube, Vca, Wave, Wavetable, WavetableVoice, PARTIALS,
    WT_FRAMES, WT_LEN,
};
#[cfg(feature = "std")]
pub use devices::{
    create_effect, effect_def, effect_registry, EffectDef, EffectDevice, EffectGroup, EffectParam,
    PlotKind,
};
pub use drift::{
    slow_drift_cutoff_mult, slow_drift_pitch_mult, SlowDrift, VoiceDrift, SLOW_DRIFT_MAX_CENTS,
    SLOW_DRIFT_MAX_CUTOFF,
};
pub use filters::{ZdfLadder, ZdfSvf};
#[cfg(feature = "std")]
pub use instruments::{
    create_instrument, instrument_def, instrument_registry, Instrument, InstrumentDef, Preset,
    Surface,
};
pub use oversample::{
    AlignDelay, Decimator2x, DynOversampler, OversampleFactor, Oversampler, Oversampler2x,
    Oversampler4x, Oversampler8x,
};
pub use waveshape::{
    fast_tanh, fast_tanh_precise, hermite4, poly_blamp, poly_blep, AdaaAsymTube, AdaaSoftClip,
    AdaaTanh, ComplexRotator,
};

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
