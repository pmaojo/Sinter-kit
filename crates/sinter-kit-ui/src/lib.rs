//! Sinter Kit UI: componentes visuales de audio con núcleo Rust único.
//!
//! Modelo de componente, gesto, balística VU, temas como tokens y una
//! display list vectorial común que cada renderer interpreta (SVG hoy;
//! wgpu nativo y WASM+canvas en React/Tauri después). DSL declarativo en
//! Rust y YAML multi-fichero sobre el mismo modelo: el DSL declara, no
//! programa; el escape hatch es un componente Rust registrado.

#![forbid(unsafe_code)]

pub mod ballistics;
pub mod color;
pub mod component;
pub mod display;
mod draw_chicken;
pub mod draw_fader;
pub mod draw_knob;
pub mod draw_panel;
pub mod draw_rocker;
pub mod draw_util;
pub mod draw_vu;
pub mod dsl;
pub mod fingerprint;
pub mod gesture;
pub mod interactive;
pub mod param;
pub mod svg;
pub mod svg_pattern;
pub mod theme;
pub mod yaml;

pub use component::{Component, ComponentKind, FaderModel, KnobModel, Panel, RockerModel};
pub use draw_panel::draw_panel;
pub use interactive::{PanelController, PanelEvent};
pub use theme::Theme;
