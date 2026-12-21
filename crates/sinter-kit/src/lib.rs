//! # Sinter Kit — Framework y SDK de audio en Rust
//!
//! Meta-crate fachada que reúne los bloques del SDK y la capa de framework
//! tras *feature flags* limpias y un [`prelude`] ergonómico:
//!
//! ```rust,ignore
//! use sinter_kit::prelude::*;
//! ```
//!
//! Crates internos siguen siendo independientes para quien prefiera
//! dependencias mínimas (p. ej. `sinter-kit-module-sdk` en `no_std`).

#![forbid(unsafe_code)]

#[cfg(feature = "app")]
pub use sinter_kit_app as app;
#[cfg(feature = "dsp")]
pub use sinter_kit_dsp as dsp;
#[cfg(feature = "engine")]
pub use sinter_kit_engine as engine;
#[cfg(feature = "graph")]
pub use sinter_kit_graph as graph;
#[cfg(feature = "lcd")]
pub use sinter_kit_lcd as lcd;
#[cfg(feature = "logic")]
pub use sinter_kit_logic as logic;
#[cfg(feature = "mcp")]
pub use sinter_kit_mcp as mcp;
#[cfg(feature = "module-sdk")]
pub use sinter_kit_module_sdk as module_sdk;
#[cfg(feature = "plugin-host")]
pub use sinter_kit_plugin_host as plugin_host;
#[cfg(feature = "synth-api")]
pub use sinter_kit_synth_api as synth_api;
#[cfg(feature = "ui")]
pub use sinter_kit_ui as ui;

/// Importación rápida estilo framework de los tipos más frecuentes.
pub mod prelude {
    #[cfg(feature = "app")]
    pub use sinter_kit_app::{
        AppBuilder, AppCommand, AppError, Archetype, AudioEngineProvider, AudioTelemetry,
        ExtensionRegistry, MidiProvider, ParamOrigin, PersistenceProvider, Provider, SinterApp,
        SinterManifest, TransportProvider, UiBindingProvider, UiEvent,
    };
    #[cfg(feature = "engine")]
    pub use sinter_kit_engine::{AudioEffect, EngineHost, StudioEngine};
    #[cfg(feature = "logic")]
    pub use sinter_kit_logic::{
        AutomationMode, AutomationPlayer, CompiledArrangement, MidiFxChain, PolymeterSequencer,
        Project, SessionGrid, Tempo, Transport,
    };
    #[cfg(feature = "mcp")]
    pub use sinter_kit_mcp::{McpProvider, McpServer};
    #[cfg(feature = "module-sdk")]
    pub use sinter_kit_module_sdk::{SceneDef, SceneSequencer, SceneStep, StaticArena};
    #[cfg(feature = "plugin-host")]
    pub use sinter_kit_plugin_host::{PluginHost, PluginHostProvider, SandboxedPlugin};
    #[cfg(feature = "synth-api")]
    pub use sinter_kit_synth_api::{EngineEvent, EngineEventKind, Parameterized, SynthEngine};
}
