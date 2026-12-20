//! Campos y displays en vivo en YAML: `field:`, `spectrum:`,
//! `tuner:` y `pad_grid:` declaran el mismo documento que el DSL.

use crate::color::Color;
use crate::editors::EditorDoc;
use crate::fields::{FieldDoc, FieldKind};
use crate::live_displays::{PadGridDoc, SpectrumDoc, TunerDoc};
use crate::value_format::ValueFormat;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct FieldFields {
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub step: Option<f64>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub decimals: Option<u8>,
    /// tempo|level_db|frequency|pan|percent|semitones|time|plain
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub selected: Option<usize>,
    #[serde(default)]
    pub on: Option<bool>,
    #[serde(default)]
    pub range: Option<(f64, f64)>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub multiline: bool,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub open: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct SpectrumFields {
    #[serde(default)]
    pub bands: Option<usize>,
    #[serde(default)]
    pub bins_db: Vec<f32>,
    #[serde(default)]
    pub min_hz: Option<f32>,
    #[serde(default)]
    pub max_hz: Option<f32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct TunerFields {
    #[serde(default)]
    pub freq_hz: Option<f32>,
    #[serde(default)]
    pub reference_hz: Option<f32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct PadGridFields {
    #[serde(default)]
    pub cols: Option<usize>,
    #[serde(default)]
    pub rows: Option<usize>,
    #[serde(default)]
    pub labels: Vec<String>,
    /// Grupo de choke por pad (0 = libre).
    #[serde(default)]
    pub choke: Vec<u8>,
}

/// Campos que un componente YAML de esta familia puede declarar.
#[derive(Debug, Default, Deserialize)]
pub struct LiveFields {
    #[serde(default)]
    pub field: Option<FieldFields>,
    #[serde(default)]
    pub spectrum: Option<SpectrumFields>,
    #[serde(default)]
    pub tuner: Option<TunerFields>,
    #[serde(default)]
    pub pad_grid: Option<PadGridFields>,
}

/// Construye el documento; `None` si el kind no es de esta familia.
pub fn build_live(kind: &str, fields: &LiveFields) -> Result<Option<EditorDoc>, String> {
    if let Some(field_kind) = FieldKind::from_name(kind) {
        return build_field(field_kind, fields.field.as_ref()).map(Some);
    }
    Ok(match kind {
        "spectrum_analyzer" => {
            let f = fields.spectrum.as_ref();
            let mut doc = SpectrumDoc::new(f.and_then(|f| f.bands).unwrap_or(48));
            if let Some(f) = f {
                if let Some(v) = f.min_hz {
                    doc.min_hz = v.max(1.0);
                }
                if let Some(v) = f.max_hz {
                    doc.max_hz = v.max(doc.min_hz * 2.0);
                }
                if !f.bins_db.is_empty() {
                    doc.push_frame_db(&f.bins_db);
                }
            }
            Some(EditorDoc::Spectrum(doc))
        }
        "tuner" => {
            let mut doc = TunerDoc::default();
            if let Some(f) = &fields.tuner {
                doc.set_freq(f.freq_hz);
                if let Some(r) = f.reference_hz {
                    doc.reference_hz = r.clamp(400.0, 480.0);
                }
            }
            Some(EditorDoc::Tuner(doc))
        }
        "pad_grid" => {
            let f = fields.pad_grid.as_ref();
            let mut doc = PadGridDoc::new(
                f.and_then(|f| f.cols).unwrap_or(4),
                f.and_then(|f| f.rows).unwrap_or(4),
            );
            if let Some(f) = f {
                for (pad, label) in doc.pads.iter_mut().zip(&f.labels) {
                    pad.label.clone_from(label);
                }
                for (pad, group) in doc.pads.iter_mut().zip(&f.choke) {
                    pad.choke_group = *group;
                }
            }
            Some(EditorDoc::PadGrid(doc))
        }
        _ => None,
    })
}

fn build_field(kind: FieldKind, f: Option<&FieldFields>) -> Result<EditorDoc, String> {
    let mut doc = FieldDoc::new(kind);
    let Some(f) = f else {
        return Ok(EditorDoc::Field(doc));
    };
    if let Some(v) = f.min {
        doc.min = v;
    }
    if let Some(v) = f.max {
        doc.max = v;
    }
    if let Some(v) = f.step {
        doc.step = v.abs().max(f64::EPSILON);
    }
    if let Some(u) = &f.unit {
        doc.unit.clone_from(u);
    }
    if let Some(d) = f.decimals {
        doc.decimals = d.min(6);
    }
    if let Some(name) = &f.format {
        doc.format =
            ValueFormat::from_name(name).ok_or_else(|| format!("format desconocido '{name}'"))?;
    }
    if !f.options.is_empty() {
        doc.options.clone_from(&f.options);
    }
    if let Some(s) = f.selected {
        doc.selected = s.min(doc.options.len().saturating_sub(1));
        doc.highlighted = doc.selected;
    }
    if let Some(on) = f.on {
        doc.on = on;
    }
    if let Some((lo, hi)) = f.range {
        doc.lo = lo.min(hi);
        doc.hi = lo.max(hi);
    }
    if let Some(t) = &f.text {
        doc.text.clone_from(t);
    }
    doc.multiline = f.multiline;
    if let Some(hex) = &f.color {
        doc.color =
            Color::from_hex(hex).ok_or_else(|| format!("color no válido '{hex}' (usa #rrggbb)"))?;
    }
    doc.open = f.open;
    if f.min.is_none() && f.max.is_none() {
        // Rango natural del formato (tempo 40..240, pan -1..1…).
        let (min, max) = match doc.format {
            ValueFormat::Tempo => (40.0, 240.0),
            ValueFormat::LevelDb => (-60.0, 12.0),
            ValueFormat::Frequency => (20.0, 20_000.0),
            ValueFormat::Pan => (-1.0, 1.0),
            ValueFormat::Semitones => (-24.0, 24.0),
            ValueFormat::Time => (0.0, 60.0),
            _ => (0.0, 1.0),
        };
        doc.min = min;
        doc.max = max;
    }
    if let Some(v) = f.value {
        doc.set_value(v);
    }
    Ok(EditorDoc::Field(doc))
}
