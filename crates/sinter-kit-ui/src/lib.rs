//! Sinter Kit UI: componentes visuales de audio con núcleo Rust único.
//!
//! Modelo de componente, gesto, balística VU, temas como tokens y una
//! display list vectorial común que cada renderer interpreta (SVG hoy;
//! wgpu nativo y WASM+canvas en React/Tauri después). DSL declarativo en
//! Rust y YAML multi-fichero sobre el mismo modelo: el DSL declara, no
//! programa; el escape hatch es un componente Rust registrado.

#![forbid(unsafe_code)]

pub mod app_automation;
pub mod app_browser;
pub mod app_controls;
pub mod app_device;
mod app_drag;
mod app_input;
mod app_keys;
pub mod app_number;
pub mod app_session;
#[cfg(test)]
mod app_tests;
pub mod ballistics;
pub mod color;
pub mod component;
mod component_size;
mod curve_input;
pub mod display;
pub mod draw_app_automation;
pub mod draw_app_browser;
pub mod draw_app_controls;
pub mod draw_app_device;
pub mod draw_app_dialog;
pub mod draw_app_number;
pub mod draw_app_session;
mod draw_app_util;
pub mod draw_banana;
pub mod draw_buttons;
mod draw_chicken;
pub mod draw_component;
pub mod draw_curves;
pub mod draw_displays;
pub mod draw_editors;
pub mod draw_fader;
mod draw_fader_cap;
pub mod draw_keys;
pub mod draw_knob;
mod draw_knob_catalog;
mod draw_knob_metal;
mod draw_knob_pedal;
mod draw_knob_star;
pub mod draw_membrane;
pub mod draw_micro;
pub mod draw_micro_lcd;
pub mod draw_mixer;
mod draw_mixer_fader;
pub mod draw_pads;
pub mod draw_panel;
pub mod draw_patchbay;
mod draw_patchbay_parts;
pub mod draw_piano_roll;
pub mod draw_rocker;
pub mod draw_rotary;
pub mod draw_steps;
pub mod draw_switches;
pub mod draw_timeline;
pub mod draw_transport;
mod draw_transport_groups;
pub mod draw_util;
pub mod draw_vu;
pub mod draw_waveform;
pub mod draw_xy;
pub mod dsl;
mod dsl_app;
mod dsl_macro;
mod editor_input;
pub mod editors;
pub mod envelope;
pub mod eq;
pub mod fingerprint;
pub mod font;
pub mod gesture;
pub mod interactive;
mod interactive_input;
#[cfg(test)]
mod micro_tests;
pub mod mixer;
pub mod panel;
pub mod param;
pub mod patchbay;
mod patchbay_geom;
mod patchbay_graph;
mod patchbay_input;
pub mod piano_roll;
pub mod svg;
pub mod svg_pattern;
pub mod theme;
mod theme_micro;
mod theme_orbital;
pub mod timeline;
pub mod transport_bar;
mod transport_input;
pub mod waveform;
pub mod yaml;
mod yaml_app;
mod yaml_app_fields;
mod yaml_curves;
mod yaml_editors;
mod yaml_patchbay;
mod yaml_transport;

pub use app_automation::{AutomationLaneDoc, AutomationPoint};
pub use app_browser::{BrowserDoc, BrowserKind, BrowserNode, PresetItem, PresetListDoc};
pub use app_controls::{ContextMenuDoc, DialogDoc, DropdownDoc, MenuItem};
pub use app_device::{DeviceCard, DeviceChainDoc};
pub use app_number::NumberFieldDoc;
pub use app_session::{ClipState, SessionClip, SessionGridDoc, SessionTrack};
pub use component::{Component, ComponentKind, FaderModel, KnobModel, RockerModel};
pub use draw_panel::draw_panel;
pub use editors::EditorDoc;
pub use envelope::{EnvNode, EnvelopeDoc};
pub use eq::{BandKind, EqBand, EqDoc};
pub use interactive::{PanelController, PanelEvent};
pub use mixer::{ChannelStrip, StripControl};
pub use panel::Panel;
pub use patchbay::{
    PatchBayDoc, PatchCable, PatchGhost, PatchModule, PatchPort, PortDir, SignalKind,
};
pub use piano_roll::{Note, PianoRollDoc};
pub use theme::Theme;
pub use timeline::{Clip, TimelineDoc, Track};
pub use transport_bar::{Quantize, TransportBarDoc, TransportControl};
pub use waveform::WaveformDoc;
