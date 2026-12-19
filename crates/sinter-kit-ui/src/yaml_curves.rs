//! Documentos YAML de mixer strip, envolvente y EQ.

use crate::color::Color;
use crate::editors::EditorDoc;
use crate::envelope::EnvelopeDoc;
use crate::eq::{BandKind, EqBand, EqDoc};
use crate::mixer::ChannelStrip;
use crate::yaml_editors::EditorFields;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct ChannelDoc {
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub gain: Option<f32>,
    #[serde(default)]
    pub eq: Option<(f32, f32, f32)>,
    #[serde(default)]
    pub sends: Option<(f32, f32)>,
    #[serde(default)]
    pub pan: Option<f32>,
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub solo: bool,
    #[serde(default)]
    pub fader: Option<f32>,
    #[serde(default)]
    pub level: Option<f32>,
    #[serde(default)]
    pub peak: Option<f32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct EnvelopeFields {
    #[serde(default)]
    pub attack: Option<f32>,
    #[serde(default)]
    pub hold: Option<f32>,
    #[serde(default)]
    pub decay: Option<f32>,
    #[serde(default)]
    pub sustain: Option<f32>,
    #[serde(default)]
    pub release: Option<f32>,
    #[serde(default)]
    pub snap: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct BandDoc {
    pub kind: String,
    pub freq: f32,
    #[serde(default)]
    pub gain: f32,
    #[serde(default = "default_q")]
    pub q: f32,
}

fn default_q() -> f32 {
    1.0
}

fn clamp(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// Construye el documento de strip/curva según el kind.
#[must_use]
pub fn build_curve(kind: &str, fields: &EditorFields) -> Option<EditorDoc> {
    match kind {
        "mixer_strip" => {
            let mut ch = ChannelStrip::default();
            if let Some(c) = &fields.channel {
                if let Some(hex) = &c.color {
                    if let Some(color) = Color::from_hex(hex) {
                        ch.color = color;
                    }
                }
                if let Some(v) = c.gain {
                    ch.gain = clamp(v);
                }
                if let Some((hi, mid, low)) = c.eq {
                    ch.eq_high = clamp(hi);
                    ch.eq_mid = clamp(mid);
                    ch.eq_low = clamp(low);
                }
                if let Some((a, b)) = c.sends {
                    ch.send_a = clamp(a);
                    ch.send_b = clamp(b);
                }
                if let Some(v) = c.pan {
                    ch.pan = clamp(v);
                }
                ch.mute = c.mute;
                ch.solo = c.solo;
                if let Some(v) = c.fader {
                    ch.fader = clamp(v);
                }
                if let Some(v) = c.level {
                    ch.level = clamp(v);
                }
                if let Some(v) = c.peak {
                    ch.peak = clamp(v);
                }
            }
            Some(EditorDoc::Mixer(ch))
        }
        "envelope" => {
            let mut doc = EnvelopeDoc::default();
            if let Some(e) = &fields.envelope {
                if let Some(v) = e.attack {
                    doc.attack = v.clamp(0.001, 4.0);
                }
                if let Some(v) = e.hold {
                    doc.hold = v.clamp(0.0, 4.0);
                }
                if let Some(v) = e.decay {
                    doc.decay = v.clamp(0.005, 8.0);
                }
                if let Some(v) = e.sustain {
                    doc.sustain = clamp(v);
                }
                if let Some(v) = e.release {
                    doc.release = v.clamp(0.005, 8.0);
                }
                if let Some(v) = e.snap {
                    doc.snap_secs = v.max(0.0);
                }
            }
            Some(EditorDoc::Envelope(doc))
        }
        "eq_curve" => {
            let mut doc = EqDoc::default();
            if !fields.bands.is_empty() {
                doc.bands = fields
                    .bands
                    .iter()
                    .filter_map(|b| {
                        BandKind::from_name(&b.kind)
                            .map(|kind| EqBand::new(kind, b.freq, b.gain, b.q))
                    })
                    .collect();
            }
            Some(EditorDoc::Eq(doc))
        }
        _ => None,
    }
}
