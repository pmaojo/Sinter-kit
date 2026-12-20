//! Documentos de editor en YAML: notas, pistas/clips y onda sintética
//! declarados compilan al mismo modelo que el DSL Rust.

use crate::color::Color;
use crate::editors::EditorDoc;
use crate::piano_roll::{Note, PianoRollDoc};
use crate::timeline::{Clip, TimelineDoc, Track};
use crate::waveform::{synthetic_loop, WaveformDoc};
use crate::yaml_curves::{build_curve, BandDoc, ChannelDoc, EnvelopeFields};
use crate::yaml_patchbay::PatchBayFields;
use crate::yaml_transport::TransportFields;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct NoteDoc {
    pub start: f32,
    pub len: f32,
    pub midi: u8,
    #[serde(default = "default_velocity")]
    pub velocity: f32,
    #[serde(default = "default_chance")]
    pub chance: f32,
}

fn default_chance() -> f32 {
    1.0
}

fn default_velocity() -> f32 {
    0.8
}

#[derive(Debug, Default, Deserialize)]
pub struct ClipDoc {
    pub start: f32,
    pub len: f32,
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct TrackDoc {
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub clips: Vec<ClipDoc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct WaveDoc {
    /// Loop sintético declarado (sin assets): compases y tempo.
    #[serde(default = "default_bars")]
    pub bars: u32,
    #[serde(default = "default_bpm")]
    pub bpm: f32,
    #[serde(default)]
    pub selection: Option<(f32, f32)>,
    #[serde(default)]
    pub markers: Vec<f32>,
    #[serde(default)]
    pub trim: Option<(f32, f32)>,
    #[serde(default)]
    pub playhead: f32,
    #[serde(default)]
    pub px_per_sec: Option<f32>,
    /// `wave` (defecto) o `spectrogram`.
    #[serde(default)]
    pub mode: Option<String>,
}

fn default_bars() -> u32 {
    2
}
fn default_bpm() -> f32 {
    120.0
}

/// Campos de editor que un componente YAML puede declarar.
#[derive(Debug, Default, Deserialize)]
pub struct EditorFields {
    #[serde(default)]
    pub notes: Vec<NoteDoc>,
    #[serde(default)]
    pub low_midi: Option<u8>,
    #[serde(default)]
    pub high_midi: Option<u8>,
    #[serde(default)]
    pub tracks: Vec<TrackDoc>,
    #[serde(default)]
    pub loop_region: Option<(f32, f32)>,
    #[serde(default)]
    pub wave: Option<WaveDoc>,
    #[serde(default)]
    pub playhead: Option<f32>,
    #[serde(default)]
    pub snap: Option<f32>,
    #[serde(default)]
    pub px_per_beat: Option<f32>,
    #[serde(default)]
    pub channel: Option<ChannelDoc>,
    #[serde(default)]
    pub envelope: Option<EnvelopeFields>,
    #[serde(default)]
    pub bands: Vec<BandDoc>,
    #[serde(default)]
    pub transport: Option<TransportFields>,
    #[serde(default)]
    pub patchbay: Option<PatchBayFields>,
    #[serde(flatten)]
    pub app: crate::yaml_app_fields::AppFields,
    #[serde(flatten)]
    pub live: crate::yaml_fields::LiveFields,
    #[serde(flatten)]
    pub workstation: crate::yaml_workstation_fields::WorkstationFields,
    #[serde(default)]
    pub velocity_lane: Option<bool>,
}

fn hex(value: &Option<String>, fallback: Color) -> Color {
    value
        .as_deref()
        .and_then(Color::from_hex)
        .unwrap_or(fallback)
}

/// Construye el documento según el kind; `None` si no es editor.
pub fn build_editor(kind: &str, fields: &EditorFields) -> Result<Option<EditorDoc>, String> {
    Ok(match kind {
        "piano_roll" => {
            let mut doc = PianoRollDoc::new(
                fields.low_midi.unwrap_or(48),
                fields.high_midi.unwrap_or(72),
            );
            doc.notes = fields
                .notes
                .iter()
                .map(|n| Note {
                    start_beats: n.start.max(0.0),
                    len_beats: n.len.max(0.05),
                    midi: n.midi,
                    velocity: n.velocity.clamp(0.05, 1.0),
                    chance: n.chance.clamp(0.0, 1.0),
                })
                .collect();
            if let Some(p) = fields.playhead {
                doc.playhead_beats = p.max(0.0);
            }
            if let Some(s) = fields.snap {
                doc.view.snap_beats = s.max(0.01);
            }
            if let Some(px) = fields.px_per_beat {
                doc.view.px_per_beat = px.clamp(8.0, 240.0);
            }
            if let Some(scale) = &fields.workstation.scale {
                let kind = match scale.kind.as_deref() {
                    None => sinter_kit_logic::ScaleKind::Major,
                    Some(name) => sinter_kit_logic::ScaleKind::from_name(name)
                        .ok_or_else(|| format!("escala desconocida '{name}'"))?,
                };
                doc.scale = Some((scale.root % 12, kind));
            }
            if let Some(lane) = fields.velocity_lane {
                doc.velocity_lane = lane;
            }
            Some(EditorDoc::PianoRoll(doc))
        }
        "timeline" => {
            let mut doc = TimelineDoc {
                tracks: fields
                    .tracks
                    .iter()
                    .map(|t| {
                        let color = hex(&t.color, Color::rgb(238, 106, 32));
                        let mut track = Track::new(&t.name, color);
                        track.muted = t.muted;
                        track.clips = t
                            .clips
                            .iter()
                            .map(|c| Clip::new(c.start, c.len, &c.name, hex(&c.color, color)))
                            .collect();
                        track
                    })
                    .collect(),
                ..TimelineDoc::default()
            };
            if let Some((a, b)) = fields.loop_region {
                doc.set_loop(a, b);
            }
            if let Some(p) = fields.playhead {
                doc.playhead_beats = p.max(0.0);
            }
            if let Some(s) = fields.snap {
                doc.view.snap_beats = s.max(0.01);
            }
            if let Some(px) = fields.px_per_beat {
                doc.view.px_per_beat = px.clamp(8.0, 240.0);
            }
            Some(EditorDoc::Timeline(doc))
        }
        "waveform" => {
            let wave = fields.wave.as_ref();
            let bars = wave.map_or(2, |w| w.bars);
            let bpm = wave.map_or(120.0, |w| w.bpm);
            let mut doc = WaveformDoc::new(synthetic_loop(bars, bpm, 44_100), 44_100);
            if let Some(w) = wave {
                if let Some((a, b)) = w.selection {
                    doc.select(a, b);
                }
                for marker in &w.markers {
                    doc.add_marker(*marker);
                }
                if let Some((a, b)) = w.trim {
                    doc.set_trim_start(a);
                    doc.set_trim_end(b);
                }
                doc.playhead_secs = w.playhead.clamp(0.0, doc.len_secs());
                if let Some(px) = w.px_per_sec {
                    doc.px_per_sec = px.clamp(10.0, 4000.0);
                }
                if w.mode.as_deref() == Some("spectrogram") {
                    doc.mode = crate::waveform::WaveformMode::Spectrogram;
                }
            }
            Some(EditorDoc::Waveform(doc))
        }
        "mixer_strip" | "envelope" | "eq_curve" => build_curve(kind, fields),
        "transport_bar" => Some(crate::yaml_transport::build_transport(
            fields.transport.as_ref(),
        )),
        "patchbay" => {
            return crate::yaml_patchbay::build_patchbay(fields.patchbay.as_ref()).map(Some)
        }
        "session_grid" | "automation_lane" | "browser" | "preset_list" | "context_menu"
        | "modal_dialog" | "dropdown" | "number_field" | "device_chain" => {
            return crate::yaml_app::build_app(kind, &fields.app)
        }
        "scrubber" | "rack" | "device_browser" | "mixer" | "sound_readout" | "scale_menu"
        | "note_edit_menu" | "note_find" => {
            return crate::yaml_workstation::build_workstation(kind, &fields.workstation)
        }
        _ => return crate::yaml_fields::build_live(kind, &fields.live),
    })
}
