//! Cargador YAML multi-fichero: panel.yaml + theme.yaml compilan al mismo
//! modelo que el DSL Rust. serde_yaml queda aislado tras este módulo.

use crate::color::Color;
use crate::component::{Component, ComponentKind, FaderModel, KnobModel, RockerModel};
use crate::panel::Panel;
use crate::theme::Theme;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Versión de esquema soportada.
pub const SCHEMA_VERSION: u32 = 1;
#[derive(Debug, Deserialize)]
struct PanelDoc {
    schema: u32,
    title: String,
    #[serde(default = "default_theme")]
    theme: String,
    #[serde(default)]
    wood_cheeks: bool,
    #[serde(default)]
    sections: Vec<Option<String>>,
    rows: Vec<Vec<ComponentDoc>>,
}

fn default_theme() -> String {
    "classic".into()
}

#[derive(Debug, Deserialize)]
struct ComponentDoc {
    id: String,
    kind: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    bind: Option<String>,
    #[serde(default)]
    color: Option<String>,
    #[serde(default)]
    value: Option<f32>,
    #[serde(default)]
    value_r: Option<f32>,
    #[serde(default)]
    default: Option<f32>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    steps: Option<String>,
    #[serde(default)]
    positions: Option<u8>,
    #[serde(default)]
    aux: Option<f32>,
    #[serde(flatten)]
    editor: crate::yaml_editors::EditorFields,
}

#[derive(Debug, Deserialize)]
struct ThemeDoc {
    schema: u32,
    #[serde(default = "default_theme")]
    base: String,
    #[serde(default)]
    tokens: BTreeMap<String, String>,
}

/// Carga panel y tema desde textos YAML; errores legibles con contexto.
pub fn load_panel(panel_yaml: &str, theme_yaml: Option<&str>) -> Result<(Panel, Theme), String> {
    let doc: PanelDoc =
        serde_yaml::from_str(panel_yaml).map_err(|e| format!("panel.yaml no válido: {e}"))?;
    if doc.schema != SCHEMA_VERSION {
        return Err(format!(
            "panel.yaml: esquema {} no soportado (esperado {SCHEMA_VERSION})",
            doc.schema
        ));
    }
    let mut panel = Panel::new(&doc.title);
    panel.theme_name = doc.theme.clone();
    panel.wood_cheeks = doc.wood_cheeks;
    panel.row_sections = doc.sections.clone();
    for row in &doc.rows {
        let mut comps = Vec::new();
        for c in row {
            comps.push(convert(c)?);
        }
        panel.rows.push(comps);
    }
    panel.validate().map_err(|e| format!("panel.yaml: {e}"))?;

    let mut theme = Theme::by_name(&doc.theme).ok_or_else(|| {
        format!(
            "tema desconocido en panel.yaml: '{}' (classic|modern|classic_synth|west_coast|orbital_poly|micro_graphite|studio_dark)",
            doc.theme
        )
    })?;
    if let Some(text) = theme_yaml {
        let tdoc: ThemeDoc =
            serde_yaml::from_str(text).map_err(|e| format!("theme.yaml no válido: {e}"))?;
        if tdoc.schema != SCHEMA_VERSION {
            return Err(format!(
                "theme.yaml: esquema {} no soportado (esperado {SCHEMA_VERSION})",
                tdoc.schema
            ));
        }
        theme = Theme::by_name(&tdoc.base)
            .ok_or_else(|| format!("tema base desconocido en theme.yaml: '{}'", tdoc.base))?;
        for (key, value) in &tdoc.tokens {
            theme
                .apply_token(key, value)
                .map_err(|e| format!("theme.yaml: {e}"))?;
        }
        panel.theme_name = tdoc.base;
    }
    Ok((panel, theme))
}

fn convert(doc: &ComponentDoc) -> Result<Component, String> {
    let color = match &doc.color {
        Some(hex) => Some(
            Color::from_hex(hex)
                .ok_or_else(|| format!("'{}': color no válido '{hex}' (usa #rrggbb)", doc.id))?,
        ),
        None => None,
    };
    let model = doc.model.as_deref().unwrap_or("");
    let kind = match doc.kind.as_str() {
        "knob" => ComponentKind::Knob(KnobModel::from_name(model, color).ok_or_else(|| {
            format!("'{}': modelo de knob desconocido '{model}'", doc.id)
        })?),
        "fader" => ComponentKind::Fader(FaderModel::from_name(model, color).ok_or_else(|| {
            format!("'{}': modelo de fader desconocido '{model}'", doc.id)
        })?),
        "vu_twin" => ComponentKind::VuTwin,
        "button" => ComponentKind::Button(color.unwrap_or(Color::rgb(210, 52, 44))),
        "rocker" => ComponentKind::Rocker(
            RockerModel::from_name(if model.is_empty() { "orange" } else { model }, color)
                .ok_or_else(|| {
                    format!(
                        "'{}': modelo de rocker desconocido '{model}' (orange|teal|custom)",
                        doc.id
                    )
                })?,
        ),
        "led" => ComponentKind::Led(color.unwrap_or(Color::rgb(232, 48, 38))),
        "led_button" => ComponentKind::LedButton(color.unwrap_or(Color::rgb(62, 204, 92))),
        "bat_toggle" => ComponentKind::BatToggle,
        "membrane_button" => ComponentKind::MembraneButton(color.unwrap_or(Color::rgb(232, 48, 38))),
        "latching_button" => ComponentKind::LatchingButton(color.unwrap_or(Color::rgb(238, 106, 32))),
        "rotary_switch" => ComponentKind::RotarySwitch(doc.positions.unwrap_or(4)),
        "jack" => ComponentKind::Jack,
        "banana_jack" => ComponentKind::BananaJack(color.unwrap_or(Color::rgb(34, 34, 36))),
        "lcd" => ComponentKind::Lcd, "led_display" => ComponentKind::LedDisplay,
        "program_dial" => ComponentKind::ProgramDial(doc.positions.unwrap_or(8)),
        "backlit_button" => ComponentKind::BacklitButton(color.unwrap_or(Color::rgb(178, 164, 232))),
        "mini_lcd" => ComponentKind::MiniLcd,
        "preset_button" => ComponentKind::PresetButton(color.unwrap_or(Color::rgb(244, 110, 28))),
        "pad" => ComponentKind::Pad(color.unwrap_or(Color::rgb(238, 106, 32))),
        "step_row" => ComponentKind::StepRow,
        "xy_pad" => ComponentKind::XyPad,
        "hslider" => ComponentKind::HSlider,
        "led_meter" => ComponentKind::LedMeter,
        "piano" => ComponentKind::Piano,
        "pitch_bend" => ComponentKind::PitchBend,
        "mod_wheel" => ComponentKind::ModWheel,
        "piano_roll" => ComponentKind::PianoRoll,
        "timeline" => ComponentKind::Timeline,
        "waveform" => ComponentKind::Waveform,
        "mixer_strip" => ComponentKind::MixerStrip,
        "envelope" => ComponentKind::Envelope,
        "eq_curve" => ComponentKind::EqCurve,
        "transport_bar" => ComponentKind::TransportBar,
        "patchbay" => ComponentKind::PatchBay,
        "session_grid" => ComponentKind::SessionGrid,
        "automation_lane" => ComponentKind::AutomationLane,
        "browser" => ComponentKind::Browser,
        "preset_list" => ComponentKind::PresetList,
        "context_menu" => ComponentKind::ContextMenu,
        "modal_dialog" => ComponentKind::ModalDialog,
        "dropdown" => ComponentKind::Dropdown,
        "number_field" => ComponentKind::NumberField,
        "device_chain" => ComponentKind::DeviceChain,
        "parameter_field" => ComponentKind::ParameterField,
        "slider_field" => ComponentKind::SliderField,
        "choice_field" => ComponentKind::ChoiceField,
        "switch_field" => ComponentKind::SwitchField,
        "select_field" => ComponentKind::SelectField,
        "range_field" => ComponentKind::RangeField,
        "text_field" => ComponentKind::TextField,
        "color_field" => ComponentKind::ColorField,
        "action_field" => ComponentKind::ActionField,
        "value_display" => ComponentKind::ValueDisplay,
        "spectrum_analyzer" => ComponentKind::SpectrumAnalyzer,
        "tuner" => ComponentKind::Tuner,
        "pad_grid" => ComponentKind::PadGrid,
        "scrubber" => ComponentKind::Scrubber,
        "rack" => ComponentKind::Rack,
        "device_browser" => ComponentKind::DeviceBrowser,
        "mixer" => ComponentKind::Mixer,
        "sound_readout" => ComponentKind::SoundReadout,
        "scale_menu" => ComponentKind::ScaleMenu,
        "note_edit_menu" => ComponentKind::NoteEditMenu,
        "note_find" => ComponentKind::NoteFind,
        other => {
            return Err(format!(
                "'{}': tipo desconocido '{other}' (knob|fader|vu_twin|button|rocker|led|\
                 led_button|bat_toggle|membrane_button|latching_button|rotary_switch|jack|banana_jack|lcd|led_display|preset_button|program_dial|backlit_button|mini_lcd|pad|step_row|xy_pad|\
                 hslider|led_meter|piano|pitch_bend|mod_wheel|piano_roll|timeline|waveform|mixer_strip|envelope|eq_curve|transport_bar|patchbay|session_grid|automation_lane|browser|preset_list|context_menu|modal_dialog|dropdown|number_field|device_chain|parameter_field|slider_field|choice_field|switch_field|select_field|range_field|text_field|color_field|action_field|value_display|spectrum_analyzer|tuner|pad_grid|scrubber|rack|device_browser|mixer|sound_readout|scale_menu|note_edit_menu|note_find)",
                doc.id
            ))
        }
    };
    let mut comp = Component::new(&doc.id, kind);
    if let Some(label) = &doc.label {
        comp.label = label.clone();
    }
    comp.binding = doc.bind.clone();
    if let Some(v) = doc.value {
        comp.value = v;
    }
    if let Some(v) = doc.value_r {
        comp.value_r = v;
    }
    if let Some(d) = doc.default {
        comp.default = d;
    }
    if let Some(t) = &doc.text {
        comp.text = t.clone();
    }
    if let Some(steps) = &doc.steps {
        comp.steps = crate::dsl::parse_steps(steps);
    }
    if let Some(aux) = doc.aux {
        comp.aux = aux.clamp(0.0, 1.0);
    }
    if let Some(editor) = crate::yaml_editors::build_editor(&doc.kind, &doc.editor)
        .map_err(|e| format!("'{}': {e}", doc.id))?
    {
        comp.editor = Some(editor);
    }
    Ok(comp)
}

#[cfg(test)]
#[path = "yaml_tests.rs"]
mod tests;
