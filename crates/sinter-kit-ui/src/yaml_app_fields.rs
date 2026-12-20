//! Campos YAML de la capa aplicación (estructuras de declaración).

use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct SessionClipDoc {
    pub name: String,
    #[serde(default = "four")]
    pub len_bars: f32,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub progress: f32,
}
fn four() -> f32 {
    4.0
}

#[derive(Debug, Default, Deserialize)]
pub struct SessionTrackDoc {
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub solo: bool,
    #[serde(default)]
    pub armed: bool,
    #[serde(default)]
    pub level: f32,
    /// Clips por escena; `null` = celda vacía.
    #[serde(default)]
    pub clips: Vec<Option<SessionClipDoc>>,
}

#[derive(Debug, Default, Deserialize)]
pub struct SessionFields {
    #[serde(default)]
    pub scenes: Vec<String>,
    #[serde(default)]
    pub tracks: Vec<SessionTrackDoc>,
    #[serde(default = "yes")]
    pub blink_on: bool,
}
fn yes() -> bool {
    true
}

#[derive(Debug, Default, Deserialize)]
pub struct AutomationFields {
    #[serde(default)]
    pub param: String,
    #[serde(default = "sixteen")]
    pub len_beats: f32,
    /// Puntos `[beat, valor]` o `[beat, valor, curva]`.
    #[serde(default)]
    pub points: Vec<Vec<f32>>,
    #[serde(default)]
    pub playhead: Option<f32>,
    #[serde(default)]
    pub hover: Option<(f32, f32)>,
}
fn sixteen() -> f32 {
    16.0
}

#[derive(Debug, Default, Deserialize)]
pub struct BrowserNodeDoc {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub depth: u8,
    #[serde(default)]
    pub expanded: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
pub struct BrowserFields {
    #[serde(default)]
    pub nodes: Vec<BrowserNodeDoc>,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub selected: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
pub struct PresetDoc {
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub favorite: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct PresetFields {
    #[serde(default)]
    pub presets: Vec<PresetDoc>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub selected: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
pub struct MenuItemDoc {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub shortcut: String,
    #[serde(default)]
    pub checked: bool,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub separator: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct MenuFields {
    #[serde(default)]
    pub items: Vec<MenuItemDoc>,
    #[serde(default = "yes")]
    pub open: bool,
    #[serde(default)]
    pub highlighted: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
pub struct DialogFields {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub buttons: Vec<String>,
    #[serde(default = "yes")]
    pub open: bool,
    #[serde(default)]
    pub focused: usize,
}

#[derive(Debug, Default, Deserialize)]
pub struct DropdownFields {
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub selected: usize,
    #[serde(default)]
    pub open: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct NumberFields {
    #[serde(default)]
    pub value: f64,
    #[serde(default)]
    pub min: f64,
    #[serde(default = "one")]
    pub max: f64,
    #[serde(default = "one")]
    pub step: f64,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub decimals: u8,
}
fn one() -> f64 {
    1.0
}

#[derive(Debug, Default, Deserialize)]
pub struct DeviceDoc {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub bypassed: bool,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default = "half")]
    pub value: f32,
}
fn half() -> f32 {
    0.5
}

/// Campos de aplicación que un componente YAML puede declarar.
#[derive(Debug, Default, Deserialize)]
pub struct AppFields {
    #[serde(default)]
    pub session: Option<SessionFields>,
    #[serde(default)]
    pub automation: Option<AutomationFields>,
    #[serde(default)]
    pub browser: Option<BrowserFields>,
    #[serde(default)]
    pub preset_list: Option<PresetFields>,
    #[serde(default)]
    pub context_menu: Option<MenuFields>,
    #[serde(default)]
    pub dialog: Option<DialogFields>,
    #[serde(default)]
    pub dropdown: Option<DropdownFields>,
    #[serde(default)]
    pub number: Option<NumberFields>,
    #[serde(default)]
    pub devices: Vec<DeviceDoc>,
}
