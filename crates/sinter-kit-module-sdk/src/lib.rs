//! # sinter-kit-module-sdk
//!
//! Pure `#![no_std]` + `no_alloc` contracts for Sinter Kit modules:
//! - [`descriptor::ModuleDescriptor`]: static metadata (`const`) + compile-time state footprint.
//! - [`implementation`]: capability-separated contracts ([`EventModule`], [`AudioGeneratorModule`], [`AudioEffectModule`]).
//! - [`ports`], [`params`], [`resources`]: shared typed vocabulary across Forge and the embedded runtime.

#![no_std]

pub mod descriptor;
pub mod implementation;
pub mod params;
pub mod ports;
pub mod resources;

pub use descriptor::{ModuleDescriptor, ModuleRole};
pub use implementation::{
    AudioEffectModule, AudioGeneratorModule, EventModule, EventSink, ModuleCore,
};
pub use params::{ParamDescriptor, ParamKind, ParamValue};
pub use ports::{PortDescriptor, PortDirection, SignalKind};
pub use resources::ResourceFootprint;
