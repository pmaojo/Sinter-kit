//! # sinter-kit-module-sdk
//!
//! Pure `#![no_std]` + `no_alloc` contracts and embedded primitives for Sinter Kit:
//! - [`descriptor::ModuleDescriptor`]: static metadata (`const`) + compile-time state footprint.
//! - [`implementation`]: capability-separated contracts ([`EventModule`], [`AudioGeneratorModule`], [`AudioEffectModule`]).
//! - [`ports`], [`params`], [`resources`]: shared typed vocabulary for desktop and embedded runtimes.
//! - [`arena`]: 16-byte-aligned [`StaticArena`] for deterministic `no_alloc` instantiation.
//! - [`scene_seq`]: zero-allocation [`SceneSequencer`] with quantized scene changes.

#![no_std]

pub mod arena;
pub mod descriptor;
pub mod implementation;
pub mod params;
pub mod ports;
pub mod resources;
pub mod scene_seq;

pub use arena::{ArenaError, StaticArena};
pub use descriptor::{ModuleDescriptor, ModuleRole};
pub use implementation::{
    AudioEffectModule, AudioGeneratorModule, EventModule, EventSink, ModuleCore,
};
pub use params::{ParamDescriptor, ParamKind, ParamValue};
pub use ports::{PortDescriptor, PortDirection, SignalKind};
pub use resources::ResourceFootprint;
pub use scene_seq::{
    SceneDef, SceneSequencer, SceneStep, MAX_NOTES_PER_CHANNEL, MAX_SCENE_CHANNELS,
};
