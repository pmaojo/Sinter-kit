//! `sinter-kit-app`: capa de framework (estilo Laravel) sobre el SDK de
//! Sinter Kit.
//!
//! Reúne el motor de audio (`sinter-kit-engine`), la lógica de proyecto y
//! transporte (`sinter-kit-logic`) y los paneles declarativos
//! (`sinter-kit-ui`) tras un único *App Kernel* headless (`SinterApp`)
//! compuesto mediante *Service Providers*.

#![forbid(unsafe_code)]

pub mod binding;
pub mod builder;
pub mod error;
pub mod extensions;
pub mod kernel;
mod kernel_io;
pub mod manifest;
pub mod provider;
pub mod types;

pub use binding::{ParamBinding, ParamOrigin, ParamRegistry};
pub use builder::AppBuilder;
pub use error::AppError;
pub use extensions::{ExtensionRegistry, GraphNodeEntry, GraphNodeFactory, UiComponentSpec};
pub use kernel::SinterApp;
pub use manifest::{Archetype, SinterManifest};
pub use provider::{
    AudioEngineProvider, BuildContext, MidiProvider, PersistenceProvider, Provider,
    TransportProvider, UiBindingProvider,
};
pub use types::{AppCommand, AudioTelemetry, UiEvent};
