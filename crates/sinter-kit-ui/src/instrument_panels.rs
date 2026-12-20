//! Paneles declarativos de instrumentos: un `Panel` `studio_dark`
//! por instrumento, con LCD de preset, knobs/faders enlazados a
//! cada parámetro (drawbars y registros/pistas como faders) y la
//! superficie de interpretación: teclado, rejilla de pads o pad.

use crate::color::Color;
use crate::component::{Component, ComponentKind, FaderModel, KnobModel};
use crate::editors::EditorDoc;
use crate::fields::{FieldDoc, FieldKind};
use crate::instrument_panels_data::{InstrumentPanelDef, INSTRUMENT_PANELS};
use crate::live_displays::PadGridDoc;
use crate::panel::Panel;
use crate::param::{ParamSpec, Taper};

pub use crate::instrument_panels_data::INSTRUMENT_PANELS as INSTRUMENT_PANEL_DEFS;

/// Definición de panel por id de instrumento.
#[must_use]
pub fn instrument_panel_def(id: &str) -> Option<&'static InstrumentPanelDef> {
    INSTRUMENT_PANELS.iter().find(|d| d.id == id)
}

/// Opciones de parámetros discretos (field en vez de knob).
fn choices(def: &InstrumentPanelDef, param_id: &str) -> Option<&'static [&'static str]> {
    match (def.id, param_id) {
        ("mono_synth", "wave") => Some(&["Saw", "Square", "Triangle"]),
        ("pocket_synth" | "wave_shaper_synth", "wave") => {
            Some(&["Saw", "Square", "Triangle", "Sine"])
        }
        ("organ", "rotary") => Some(&["Stop", "Slow", "Fast"]),
        ("fm_synth", "algorithm") => Some(&["Stack", "Pairs", "Parallel", "Additive"]),
        ("sampler", "mode") => Some(&["One-Shot", "Gate"]),
        _ => None,
    }
}

/// Parámetros que se dibujan como fader (drawbars, registros, pistas).
fn is_fader(def: &InstrumentPanelDef, param_id: &str) -> bool {
    param_id.starts_with("drawbar")
        || matches!(
            (def.id, param_id),
            ("string_machine", "violin" | "viola" | "cello" | "bass")
                | ("tape_keys", "flutes" | "strings" | "choir")
        )
}

fn param_component(
    def: &InstrumentPanelDef,
    param: &crate::effect_panels_data::EffectPanelParam,
) -> Component {
    let spec = ParamSpec {
        min: param.min,
        max: param.max,
        default: param.default,
        taper: if param.log { Taper::Log } else { Taper::Linear },
        unit: param.unit.into(),
    };
    let kind = if choices(def, param.id).is_some() {
        ComponentKind::ChoiceField
    } else if is_fader(def, param.id) {
        ComponentKind::Fader(FaderModel::SlimColor(Color::rgb(249, 115, 22)))
    } else {
        ComponentKind::Knob(KnobModel::SmoothMatte)
    };
    let mut comp = Component::new(param.id, kind);
    comp.label = param.label.to_uppercase();
    comp.binding = Some(format!("{}.{}", def.id, param.id));
    comp.value = spec.default_norm();
    comp.default = comp.value;
    comp.param = spec;
    if let Some(options) = choices(def, param.id) {
        let mut doc = FieldDoc::new(FieldKind::Choice);
        doc.options = options.iter().map(|o| (*o).into()).collect();
        doc.selected = (param.default.round() as usize).min(options.len() - 1);
        doc.value = f64::from(param.default);
        doc.min = f64::from(param.min);
        doc.max = f64::from(param.max);
        comp.editor = Some(EditorDoc::Field(doc));
    }
    comp
}

fn header_rows(def: &InstrumentPanelDef) -> Vec<Vec<Component>> {
    let mut lcd = Component::new("display", ComponentKind::Lcd);
    lcd.label = def.name.to_uppercase();
    lcd.text = def.presets.first().copied().unwrap_or("").into();
    let mut meter = Component::new("level", ComponentKind::LedMeter);
    meter.label = "LEVEL".into();
    meter.value = 0.62;
    meter.aux = 0.78;
    // Un botón por preset (el LCD nombra el elegido): un choice
    // field con 8 nombres largos desborda su celda.
    let presets: Vec<Component> = def
        .presets
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let mut button = Component::new(
                &format!("preset_{}", i + 1),
                ComponentKind::PresetButton(Color::rgb(249, 115, 22)),
            );
            button.label = format!("{}", i + 1);
            button.text = (*name).into();
            button.binding = Some(format!("{}.preset.{}", def.id, i + 1));
            button.value = if i == 0 { 1.0 } else { 0.0 };
            button.default = button.value;
            button
        })
        .collect();
    vec![vec![lcd, meter], presets]
}

fn surface_component(def: &InstrumentPanelDef) -> Component {
    match def.surface {
        "pads" => {
            let mut pads = Component::new("pads", ComponentKind::PadGrid);
            pads.label = if def.id == "sampler" {
                "SLICES".into()
            } else {
                "PADS".into()
            };
            pads.binding = Some(format!("{}.pads", def.id));
            // Sampler 4×4 slices; batería 4×2 (8 pads del kit).
            let (cols, rows) = if def.id == "sampler" { (4, 4) } else { (4, 2) };
            let mut doc = PadGridDoc::new(cols, rows);
            let labels: &[&str] = if def.id == "sampler" {
                &[
                    "S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9", "S10", "S11", "S12",
                    "S13", "S14", "S15", "S16",
                ]
            } else {
                &["KICK", "SNARE", "CLAP", "CHH", "OHH", "TOM", "RIM", "CYM"]
            };
            for (pad, label) in doc.pads.iter_mut().zip(labels) {
                pad.label = (*label).into();
            }
            if def.id == "drum_synth" {
                // Choke: hat cerrado/abierto se apagan entre sí.
                doc.pads[3].choke_group = 1;
                doc.pads[4].choke_group = 1;
            }
            pads.editor = Some(EditorDoc::PadGrid(doc));
            pads
        }
        "pad" => {
            let mut pad = Component::new("pad", ComponentKind::Pad(Color::rgb(249, 115, 22)));
            pad.label = "PLAY".into();
            pad.binding = Some(format!("{}.pad", def.id));
            pad.value = 0.0;
            pad
        }
        _ => {
            let mut keys = Component::new("keyboard", ComponentKind::Piano);
            keys.label = "KEYBOARD".into();
            keys.binding = Some(format!("{}.keyboard", def.id));
            keys
        }
    }
}

/// Panel declarativo de un instrumento (`studio_dark`), o `None`.
#[must_use]
pub fn instrument_panel(id: &str) -> Option<Panel> {
    let def = instrument_panel_def(id)?;
    let mut panel = Panel::new(def.name);
    panel.theme_name = "studio_dark".into();
    for row in header_rows(def) {
        panel.rows.push(row);
        panel.row_sections.push(Some("Instrument".into()));
    }
    // Faders juntos en su fila (drawbars/registros/pistas); el resto
    // en filas de 4 knobs/fields.
    let faders: Vec<Component> = def
        .params
        .iter()
        .filter(|p| is_fader(def, p.id))
        .map(|p| param_component(def, p))
        .collect();
    if !faders.is_empty() {
        panel.rows.push(faders);
        panel.row_sections.push(Some(
            match def.id {
                "organ" => "Drawbars",
                "string_machine" => "Registers",
                _ => "Tracks",
            }
            .into(),
        ));
    }
    let rest: Vec<Component> = def
        .params
        .iter()
        .filter(|p| !is_fader(def, p.id))
        .map(|p| param_component(def, p))
        .collect();
    for chunk in rest.chunks(4) {
        panel.rows.push(chunk.to_vec());
        panel.row_sections.push(None);
    }
    panel.rows.push(vec![surface_component(def)]);
    panel.row_sections.push(Some(
        match def.surface {
            "pads" => "Pads",
            "pad" => "Pad",
            _ => "Keyboard",
        }
        .into(),
    ));
    Some(panel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw_panel::draw_panel;
    use crate::theme::Theme;

    #[test]
    fn every_instrument_has_a_valid_studio_dark_panel() {
        assert_eq!(INSTRUMENT_PANELS.len(), 12);
        let theme = Theme::by_name("studio_dark").unwrap();
        for def in INSTRUMENT_PANELS {
            let panel = instrument_panel(def.id).unwrap();
            assert_eq!(panel.theme_name, "studio_dark");
            panel
                .validate()
                .unwrap_or_else(|e| panic!("{}: {e}", def.id));
            // Cada parámetro enlazado exactamente una vez.
            for param in def.params {
                let binding = format!("{}.{}", def.id, param.id);
                let count = panel
                    .rows
                    .iter()
                    .flatten()
                    .filter(|c| c.binding.as_deref() == Some(binding.as_str()))
                    .count();
                assert_eq!(count, 1, "{binding}");
            }
            // Superficie según el registro.
            let kinds: Vec<ComponentKind> = panel.rows.iter().flatten().map(|c| c.kind).collect();
            match def.surface {
                "keyboard" => assert!(kinds.contains(&ComponentKind::Piano), "{}", def.id),
                "pads" => assert!(kinds.contains(&ComponentKind::PadGrid), "{}", def.id),
                _ => assert!(
                    kinds.iter().any(|k| matches!(k, ComponentKind::Pad(_))),
                    "{}",
                    def.id
                ),
            }
            let dl = draw_panel(&panel, &theme);
            assert!(!dl.shapes.is_empty(), "{}: sin dibujo", def.id);
        }
        assert!(instrument_panel("no_existe").is_none());
        // Órgano: 9 faders de drawbar en una fila.
        let organ = instrument_panel("organ").unwrap();
        let drawbars = organ
            .rows
            .iter()
            .flatten()
            .filter(|c| c.id.starts_with("drawbar"))
            .count();
        assert_eq!(drawbars, 9);
    }
}
