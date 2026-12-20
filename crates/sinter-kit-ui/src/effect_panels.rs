//! Paneles declarativos de dispositivos de efecto: un `Panel`
//! `studio_dark` por dispositivo, con plot (transferencia /
//! respuesta / ecos / modulación / estéreo; curva EQ real en los
//! EQ), knobs enlazados a cada parámetro y fields para opciones.

use crate::component::{Component, ComponentKind, FaderModel, KnobModel};
use crate::editors::EditorDoc;
use crate::effect_panels_data::{EffectPanelDef, EffectPanelParam, EFFECT_PANELS};
use crate::eq::{BandKind, EqBand, EqDoc};
use crate::fields::{FieldDoc, FieldKind};
use crate::panel::Panel;
use crate::param::{ParamSpec, Taper};
use crate::plot::PlotDoc;

pub use crate::effect_panels_data::EFFECT_PANELS as EFFECT_PANEL_DEFS;

/// Definición de panel por id de dispositivo.
#[must_use]
pub fn effect_panel_def(id: &str) -> Option<&'static EffectPanelDef> {
    EFFECT_PANELS.iter().find(|d| d.id == id)
}

/// Opciones de los parámetros discretos (fields en vez de knob).
fn choices(param: &EffectPanelParam) -> Option<&'static [&'static str]> {
    match param.id {
        "mode" if param.max >= 3.0 => Some(&["LP", "BP", "HP", "Notch"]),
        "mode" => Some(&["A", "B"]),
        "phase_invert" | "mono" => Some(&["Off", "On"]),
        "shape" => Some(&["Sine", "Square"]),
        _ => None,
    }
}

fn param_component(def: &EffectPanelDef, param: &EffectPanelParam) -> Component {
    let spec = ParamSpec {
        min: param.min,
        max: param.max,
        default: param.default,
        taper: if param.log { Taper::Log } else { Taper::Linear },
        unit: param.unit.into(),
    };
    let kind = if let Some(options) = choices(param) {
        let _ = options;
        ComponentKind::ChoiceField
    } else if def.id == "graphic_eq" {
        ComponentKind::Fader(FaderModel::MixerConcave)
    } else {
        ComponentKind::Knob(KnobModel::SmoothMatte)
    };
    let mut comp = Component::new(param.id, kind);
    comp.label = param.label.to_uppercase();
    comp.binding = Some(format!("{}.{}", def.id, param.id));
    comp.value = spec.default_norm();
    comp.default = comp.value;
    comp.param = spec;
    if let Some(options) = choices(param) {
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

fn value_of(def: &EffectPanelDef, id: &str) -> f32 {
    def.params
        .iter()
        .find(|p| p.id == id)
        .map_or(0.0, |p| p.default)
}

/// Puntos del plot desde los valores por defecto declarados.
fn plot_doc(def: &EffectPanelDef) -> PlotDoc {
    let n = 49;
    let points: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let x = i as f32 / (n - 1) as f32;
            (x, plot_y(def, x))
        })
        .collect();
    let (x_label, y_label, bars, reference) = match def.plot {
        "transfer" => ("IN dB", "OUT dB", false, Some(0.5)),
        "response" => ("Hz", "dB", false, Some(0.5)),
        "echoes" => ("TIME", "LEVEL", true, None),
        "stereo" => ("L        R", "GAIN", true, None),
        _ => ("TIME", "LFO", false, Some(0.5)),
    };
    let mut doc = PlotDoc::new(&def.name.to_uppercase(), x_label, y_label, points).reference(0.0);
    doc.reference_y = reference;
    if bars {
        doc = doc.bars();
    }
    doc
}

fn plot_y(def: &EffectPanelDef, x: f32) -> f32 {
    let level = -60.0 + x * 60.0;
    match def.plot {
        "transfer" => {
            let thr = value_of(def, "threshold");
            let ratio = value_of(def, "ratio").max(1.0);
            let out = if def.id == "limiter" {
                (level + value_of(def, "input_gain")).min(value_of(def, "ceiling"))
            } else if def.id == "gate" {
                if level >= thr {
                    level
                } else {
                    level - value_of(def, "range")
                }
            } else if def.id == "expander" || def.id == "compander" {
                level - (thr - level).max(0.0) * (ratio - 1.0)
            } else if thr != 0.0 || ratio > 1.0 {
                level - (level - thr).max(0.0) * (1.0 - 1.0 / ratio)
            } else {
                // Distorsión: transferencia lineal saturada.
                let drive = 1.0 + value_of(def, "drive") * 8.0;
                return ((x * 2.0 - 1.0) * drive).tanh() * 0.5 + 0.5;
            };
            ((out + 60.0) / 60.0).clamp(0.0, 1.0)
        }
        "response" => {
            let freq = 20.0 * 1000f32.powf(x);
            let center = value_of(def, "freq").max(value_of(def, "cutoff"));
            let d = if center > 0.0 {
                (freq / center).log2()
            } else {
                0.0
            };
            let amount = value_of(def, "amount").max(value_of(def, "mix"));
            (0.5 - 0.35 * (-d * d).exp() * amount.max(0.3)).clamp(0.0, 1.0)
        }
        "echoes" => {
            let feedback = value_of(def, "feedback");
            let decay = if feedback > 0.0 {
                feedback
            } else {
                1.0 - value_of(def, "decay") - value_of(def, "damping") * 0.3
            };
            let idx = (x * 8.0).floor();
            if x * 8.0 - idx < 0.35 {
                decay.clamp(0.05, 0.95).powf(idx) * 0.9
            } else {
                0.03
            }
        }
        "stereo" => {
            let pan = value_of(def, "pan") + value_of(def, "angle") / 90.0;
            if x < 0.5 {
                0.75 - pan * 0.35
            } else {
                0.75 + pan * 0.35
            }
        }
        _ => 0.5 + 0.4 * (x * 2.0 * std::f32::consts::PI).sin(),
    }
}

fn eq_doc(def: &EffectPanelDef) -> EqDoc {
    let bands = match def.id {
        "graphic_eq" => {
            let freqs = [
                31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
            ];
            freqs
                .iter()
                .zip(def.params)
                .map(|(&f, p)| EqBand::new(BandKind::Peak, f, p.default, 1.4))
                .collect()
        }
        "channel_eq" => vec![
            EqBand::new(BandKind::LowShelf, 100.0, value_of(def, "low_gain"), 0.8),
            EqBand::new(
                BandKind::Peak,
                value_of(def, "mid_freq"),
                value_of(def, "mid_gain"),
                1.0,
            ),
            EqBand::new(BandKind::HighShelf, 8000.0, value_of(def, "high_gain"), 0.8),
        ],
        "tilt_eq" => vec![
            EqBand::new(
                BandKind::LowShelf,
                value_of(def, "pivot"),
                -value_of(def, "tilt") / 2.0,
                0.7,
            ),
            EqBand::new(
                BandKind::HighShelf,
                value_of(def, "pivot"),
                value_of(def, "tilt") / 2.0,
                0.7,
            ),
        ],
        _ => vec![
            EqBand::new(BandKind::HighPass, value_of(def, "hp_freq"), 0.0, 0.707),
            EqBand::new(BandKind::LowShelf, 150.0, value_of(def, "low_gain"), 0.8),
            EqBand::new(
                BandKind::Peak,
                value_of(def, "mid_freq"),
                value_of(def, "mid_gain"),
                value_of(def, "mid_q"),
            ),
            EqBand::new(BandKind::HighShelf, 8000.0, value_of(def, "high_gain"), 0.8),
        ],
    };
    EqDoc {
        bands,
        ..EqDoc::default()
    }
}

/// Panel declarativo de un dispositivo (`studio_dark`), o `None`.
#[must_use]
pub fn effect_panel(id: &str) -> Option<Panel> {
    let def = effect_panel_def(id)?;
    let mut panel = Panel::new(def.name);
    panel.theme_name = "studio_dark".into();
    let is_eq = matches!(
        def.id,
        "equalizer" | "channel_eq" | "graphic_eq" | "tilt_eq"
    );
    let mut plot = Component::new(
        "plot",
        if is_eq {
            ComponentKind::EqCurve
        } else {
            ComponentKind::Plot
        },
    );
    plot.label = def.group.to_uppercase();
    plot.editor = Some(if is_eq {
        EditorDoc::Eq(eq_doc(def))
    } else {
        EditorDoc::Plot(plot_doc(def))
    });
    panel.rows.push(vec![plot]);
    panel.row_sections.push(Some(def.group.into()));
    let comps: Vec<Component> = def.params.iter().map(|p| param_component(def, p)).collect();
    let per_row = if def.id == "graphic_eq" { 5 } else { 4 };
    for chunk in comps.chunks(per_row) {
        panel.rows.push(chunk.to_vec());
        panel.row_sections.push(None);
    }
    Some(panel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw_panel::draw_panel;
    use crate::theme::Theme;

    #[test]
    fn every_device_has_a_valid_studio_dark_panel() {
        assert_eq!(EFFECT_PANELS.len(), 35);
        let theme = Theme::by_name("studio_dark").unwrap();
        for def in EFFECT_PANELS {
            let panel = effect_panel(def.id).unwrap();
            assert_eq!(panel.theme_name, "studio_dark");
            panel
                .validate()
                .unwrap_or_else(|e| panic!("{}: {e}", def.id));
            let bound = panel
                .rows
                .iter()
                .flatten()
                .filter(|c| c.binding.is_some())
                .count();
            assert_eq!(bound, def.params.len(), "{}", def.id);
            let dl = draw_panel(&panel, &theme);
            assert!(!dl.shapes.is_empty(), "{}: sin dibujo", def.id);
        }
        assert!(effect_panel("no_existe").is_none());
    }
}
