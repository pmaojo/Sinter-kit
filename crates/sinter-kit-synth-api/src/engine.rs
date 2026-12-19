//! Contrato de motor: núcleo RT segregado de las capacidades opcionales.

#[cfg(feature = "std")]
/// Adaptador a `AudioInstrument` sin asignaciones.
pub mod adapter;
#[cfg(feature = "std")]
pub mod capabilities;
#[cfg(feature = "std")]
pub mod contract;
/// Frames estéreo e instrumento sin `std`.
pub mod frame;
/// Descriptores de parámetros y presets.
pub mod params;
#[cfg(feature = "std")]
/// Arnés de conformidad RT.
pub mod testing;

#[cfg(feature = "std")]
pub use adapter::SynthEngineAdapter;
#[cfg(feature = "std")]
pub use capabilities::{AudioInput, ExtraSends, Parameterized, PresetBank, SampleHost};
#[cfg(feature = "std")]
pub use contract::SynthEngine;
pub use frame::{debug_assert_stereo_pair, AudioInstrument, StereoFrame};
#[cfg(feature = "std")]
pub use params::FactoryPreset;
pub use params::ParamDescriptor;

#[cfg(all(test, feature = "std"))]
mod tests;
