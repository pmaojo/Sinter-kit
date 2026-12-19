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
            "tema desconocido en panel.yaml: '{}' (classic|modern|classic_synth|west_coast)",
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
        "membrane_button" => {
            ComponentKind::MembraneButton(color.unwrap_or(Color::rgb(232, 48, 38)))
        }
        "latching_button" => {
            ComponentKind::LatchingButton(color.unwrap_or(Color::rgb(238, 106, 32)))
        }
        "rotary_switch" => ComponentKind::RotarySwitch(doc.positions.unwrap_or(4)),
        "jack" => ComponentKind::Jack,
        "banana_jack" => ComponentKind::BananaJack(color.unwrap_or(Color::rgb(34, 34, 36))),
        "lcd" => ComponentKind::Lcd,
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
        other => {
            return Err(format!(
                "'{}': tipo desconocido '{other}' (knob|fader|vu_twin|button|rocker|led|\
                 led_button|bat_toggle|membrane_button|latching_button|rotary_switch|jack|banana_jack|lcd|pad|step_row|xy_pad|\
                 hslider|led_meter|piano|pitch_bend|mod_wheel|piano_roll|timeline|waveform|mixer_strip|envelope|eq_curve|transport_bar|patchbay)",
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
mod tests {
    use super::*;
    const PANEL: &str = "\
schema: 1
title: DEMO
theme: classic
rows:
  - - id: cutoff
      kind: knob
      model: chicken_head
      label: CUTOFF
      bind: filter.cutoff
      value: 0.72
    - id: master
      kind: vu_twin
      label: MASTER
      value: 0.8
      value_r: 0.74
";
    #[test]
    fn loads_panel_and_theme_tokens() {
        let (panel, theme) = load_panel(
            PANEL,
            Some("schema: 1\nbase: modern\ntokens:\n  accent: \"#ff0000\"\n"),
        )
        .unwrap();
        assert_eq!(panel.rows[0].len(), 2);
        assert_eq!(theme.accent, Color::rgb(255, 0, 0));
        assert_eq!(panel.theme_name, "modern");
    }
    #[test]
    fn loads_classic_synth_rocker_cheeks_and_sections() {
        let yaml = "schema: 1\ntitle: SYNTH\ntheme: classic_synth\nwood_cheeks: true\n\
                    sections: [FILTER]\nrows:\n  - - id: mod\n      kind: rocker\n      \
                    model: teal\n      label: MODULATION\n      value: 1.0\n";
        let (panel, theme) = load_panel(yaml, None).unwrap();
        assert_eq!(theme.name, "classic_synth");
        assert!(panel.wood_cheeks);
        assert_eq!(panel.section(0), Some("FILTER"));
        assert!(matches!(
            panel.rows[0][0].kind,
            ComponentKind::Rocker(RockerModel::Teal)
        ));
    }
    #[test]
    fn loads_west_coast_banana_and_blue_knob() {
        let yaml = "schema: 1\ntitle: SHIFT\ntheme: west_coast\nsections: [REFERENCE]\nrows:\n  - - {id: in, kind: banana_jack, color: \"#1e54b2\", label: in}\n    - {id: amount, kind: knob, model: smooth_matte, label: amount, value: 0.6}\n";
        let (panel, theme) = load_panel(yaml, None).unwrap();
        assert_eq!(theme.name, "west_coast");
        assert!(matches!(
            panel.rows[0][0].kind,
            ComponentKind::BananaJack(_)
        ));
        assert!(crate::draw_panel::draw_panel(&panel, &theme).shapes.len() >= 3);
    }
    #[test]
    fn readable_errors() {
        assert!(load_panel("schema: 9\ntitle: X\nrows: []\n", None)
            .unwrap_err()
            .contains("esquema 9"));
        let bad = PANEL.replace("chicken_head", "inventado");
        assert!(load_panel(&bad, None)
            .unwrap_err()
            .contains("modelo de knob desconocido"));
        assert!(load_panel("esto: [no es panel", None).is_err());
    }
    #[test]
    fn knob_catalog_models_parse_and_draw() {
        let names = "chicken_head knurled_alu skirted star_bakelite mini_color \
            faceted_skirt faceted_alu_top wedge_pointer fine_ribbed conical_skirt_alu \
            winged ribbed_silver_top chrome_skirt smooth_matte solid_alu \
            alu_skirt_triangle knurled_metal_slot bone_faceted"
            .split_whitespace();
        let theme = Theme::classic_synth();
        for name in names {
            let model = KnobModel::from_name(name, None).expect(name);
            let mut comp = Component::new("k", ComponentKind::Knob(model));
            comp.value = 0.62;
            let shapes = crate::draw_knob::draw_knob(
                &theme,
                crate::display::Rect::new(0.0, 0.0, 112.0, 134.0),
                &comp,
                model,
            );
            assert!(shapes.len() > 10, "{name}: {} formas", shapes.len());
        }
    }
}
