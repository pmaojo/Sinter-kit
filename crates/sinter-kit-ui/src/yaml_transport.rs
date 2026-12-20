//! Documento YAML de la barra de transporte: el estado declarado
//! compila al mismo modelo que el DSL Rust.

use crate::editors::EditorDoc;
use crate::transport_bar::{Quantize, TransportBarDoc};
use serde::Deserialize;
use sinter_kit_logic::TimeSignature;

#[derive(Debug, Default, Deserialize)]
pub struct TransportFields {
    #[serde(default)]
    pub bpm: Option<f64>,
    /// `stopped` | `playing` | `recording`.
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub position_beats: Option<f64>,
    #[serde(default)]
    pub record_armed: bool,
    #[serde(default)]
    pub blink_on: Option<bool>,
    /// `1/4` | `1/8` | `1/16` | `1/32`.
    #[serde(default)]
    pub quantize: Option<String>,
    #[serde(default)]
    pub metronome: bool,
    /// `[numerador, denominador]`, p. ej. `[3, 4]`.
    #[serde(default)]
    pub signature: Option<(u8, u8)>,
    /// Región de loop `[inicio, fin]` en beats.
    #[serde(default)]
    pub loop_region: Option<(f64, f64)>,
    /// Región de punch `[inicio, fin]` en beats.
    #[serde(default)]
    pub punch_region: Option<(f64, f64)>,
    /// Compases de count-in (0..=4).
    #[serde(default)]
    pub count_in_bars: Option<u8>,
}

/// Construye el documento de transporte desde sus campos YAML.
#[must_use]
pub fn build_transport(fields: Option<&TransportFields>) -> EditorDoc {
    let mut doc = TransportBarDoc::default();
    if let Some(f) = fields {
        if let Some(bpm) = f.bpm {
            doc.set_bpm(bpm);
        }
        if let Some((num, den)) = f.signature {
            doc.signature = TimeSignature::new(num, den);
        }
        if let Some(pos) = f.position_beats {
            doc.transport.set_position_beats(pos);
        }
        if let Some(q) = f.quantize.as_deref().and_then(Quantize::from_name) {
            doc.quantize = q;
        }
        doc.metronome = f.metronome;
        if let Some((a, b)) = f.loop_region {
            doc.transport.loop_region = sinter_kit_logic::LoopRegion::new(a, b);
        }
        if let Some((a, b)) = f.punch_region {
            doc.transport.punch_region = sinter_kit_logic::LoopRegion::new(a, b);
        }
        if let Some(bars) = f.count_in_bars {
            doc.set_count_in_bars(bars);
        }
        doc.record_armed = f.record_armed;
        doc.blink_on = f.blink_on.unwrap_or(f.record_armed);
        match f.state.as_deref() {
            Some("playing") => doc.transport.play(),
            Some("recording") => {
                doc.record_armed = true;
                doc.blink_on = true;
                doc.transport.record();
            }
            _ => {}
        }
    }
    EditorDoc::Transport(doc)
}
