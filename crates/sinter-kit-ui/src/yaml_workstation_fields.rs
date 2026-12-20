//! Campos YAML de la familia workstation (ver `yaml_workstation`).

use serde::Deserialize;

fn half() -> f32 {
    0.5
}
fn fader_default() -> f32 {
    0.75
}
fn one() -> f32 {
    1.0
}

#[derive(Debug, Default, Deserialize)]
pub struct CueDoc {
    pub beat: f32,
    #[serde(default)]
    pub label: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct ScrubberFields {
    #[serde(default)]
    pub len_beats: Option<f32>,
    #[serde(default)]
    pub position_beats: f32,
    #[serde(default)]
    pub loop_region: Option<(f32, f32)>,
    #[serde(default)]
    pub cues: Vec<CueDoc>,
    #[serde(default)]
    pub playing: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct MacroMapDoc {
    pub target: String,
    #[serde(default)]
    pub min: f32,
    #[serde(default = "one")]
    pub max: f32,
    #[serde(default)]
    pub curve: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct MacroDoc {
    pub name: String,
    #[serde(default = "half")]
    pub value: f32,
    #[serde(default)]
    pub mappings: Vec<MacroMapDoc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ChainDoc {
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default = "fader_default")]
    pub gain: f32,
    #[serde(default = "half")]
    pub pan: f32,
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub solo: bool,
    #[serde(default)]
    pub devices: Vec<crate::yaml_app_fields::DeviceDoc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct RackFields {
    #[serde(default)]
    pub macros: Vec<MacroDoc>,
    #[serde(default)]
    pub chains: Vec<ChainDoc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShelfItemDoc {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShelfDoc {
    pub name: String,
    #[serde(default)]
    pub items: Vec<ShelfItemDoc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShelvesFields {
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub shelves: Vec<ShelfDoc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct StripDoc {
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default = "fader_default")]
    pub fader: f32,
    #[serde(default = "half")]
    pub pan: f32,
    #[serde(default)]
    pub sends: Option<(f32, f32)>,
    /// `[pre_a, pre_b]`.
    #[serde(default)]
    pub sends_pre: Option<(bool, bool)>,
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub solo: bool,
    #[serde(default)]
    pub level: f32,
}

#[derive(Debug, Default, Deserialize)]
pub struct MixerFields {
    #[serde(default)]
    pub channels: Vec<StripDoc>,
    #[serde(default)]
    pub returns: Vec<StripDoc>,
    #[serde(default)]
    pub master: Option<StripDoc>,
    #[serde(default)]
    pub send_names: Option<(String, String)>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ReadoutFields {
    #[serde(default)]
    pub label: Option<String>,
    /// Formato de `ValueFormat` (`level_db`, `frequency`, `tempo`…).
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub warn_above: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ScaleFields {
    /// Raíz 0..=11.
    #[serde(default)]
    pub root: u8,
    /// Nombre del catálogo (`major`, `dorian`, `blues`…).
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub grid_beats: Option<f32>,
    /// Modo de note find (`same_pitch`, `out_of_scale`, `soft`…).
    #[serde(default)]
    pub find_mode: Option<String>,
}

/// Campos workstation que un componente YAML puede declarar.
#[derive(Debug, Default, Deserialize)]
pub struct WorkstationFields {
    #[serde(default)]
    pub scrubber: Option<ScrubberFields>,
    #[serde(default)]
    pub rack: Option<RackFields>,
    #[serde(default)]
    pub shelves: Option<ShelvesFields>,
    #[serde(default)]
    pub mixer: Option<MixerFields>,
    #[serde(default)]
    pub readout: Option<ReadoutFields>,
    #[serde(default)]
    pub scale: Option<ScaleFields>,
}
