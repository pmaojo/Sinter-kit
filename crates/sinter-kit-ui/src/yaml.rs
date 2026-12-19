//! Cargador YAML multi-fichero: panel.yaml + theme.yaml compilan al mismo
//! modelo que el DSL Rust. serde_yaml queda aislado tras este módulo.

use crate::color::Color;
use crate::component::{Component, ComponentKind, FaderModel, KnobModel, Panel, RockerModel};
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
            "tema desconocido en panel.yaml: '{}' (classic|modern|classic_synth)",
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
            format!(
                "'{}': modelo de knob desconocido '{model}' \
                     (chicken_head|knurled_alu|skirted|star_bakelite|mini_color)",
                doc.id
            )
        })?),
        "fader" => ComponentKind::Fader(FaderModel::from_name(model, color).ok_or_else(|| {
            format!(
                "'{}': modelo de fader desconocido '{model}' \
                     (mixer_concave|chunky_color|panel_bank)",
                doc.id
            )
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
        other => {
            return Err(format!(
                "'{}': tipo desconocido '{other}' (knob|fader|vu_twin|button|rocker)",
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
}
