//! Hosting de plugins de terceros (CLAP/VST3) para Sinter Kit con
//! `preflight`, `quarantine` persistente y `sandbox` de fallo seguro.

#![forbid(unsafe_code)]

pub mod preflight;
pub mod quarantine;
pub mod registry;
pub mod sandbox;
pub mod types;

pub use preflight::{
    run_preflight, ChildProcessProbe, FileExistsProbe, PreflightOutcome, PreflightProbe,
};
pub use quarantine::{Quarantine, QuarantineEntry};
pub use registry::{PluginHost, PluginHostProvider};
pub use sandbox::{SandboxConfig, SandboxState, SandboxedPlugin};
pub use types::{
    HostedPlugin, PluginBackend, PluginCategory, PluginDescriptor, PluginError, PluginFormat,
    PluginParamInfo,
};
