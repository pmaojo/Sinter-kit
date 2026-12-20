//! Documentos YAML de la familia workstation: scrubber, rack,
//! estanterías, mesa, readout y menús de notas declarados compilan
//! al mismo modelo que el DSL Rust. Declara, no programa.

use crate::app_device::DeviceCard;
use crate::color::Color;
use crate::device_browser::{DeviceBrowserDoc, Shelf, ShelfItem};
use crate::editors::EditorDoc;
use crate::mixer::{ChannelStrip, StripKind};
use crate::mixer_doc::MixerDoc;
use crate::note_menu::{NoteEditMenuDoc, NoteFindDoc, NoteFindMode, ScaleMenuDoc};
use crate::rack::{MacroCurve, MacroMapping, RackChain, RackDoc, RackMacro};
use crate::readout::SoundReadoutDoc;
use crate::scrubber::{Cue, ScrubberDoc};
use crate::value_format::ValueFormat;
use crate::yaml_workstation_fields::*;
use sinter_kit_logic::ScaleKind;

fn hex(value: &Option<String>, fallback: Color) -> Color {
    value
        .as_deref()
        .and_then(Color::from_hex)
        .unwrap_or(fallback)
}

fn strip(doc: &StripDoc, kind: StripKind) -> ChannelStrip {
    let mut strip = ChannelStrip {
        name: doc.name.clone(),
        kind,
        color: hex(&doc.color, Color::rgb(238, 106, 32)),
        fader: doc.fader.clamp(0.0, 1.0),
        pan: doc.pan.clamp(0.0, 1.0),
        mute: doc.mute,
        solo: doc.solo,
        level: doc.level.clamp(0.0, 1.0),
        ..ChannelStrip::default()
    };
    if let Some((a, b)) = doc.sends {
        strip.send_a = a.clamp(0.0, 1.0);
        strip.send_b = b.clamp(0.0, 1.0);
    }
    if let Some((a, b)) = doc.sends_pre {
        strip.send_pre_a = a;
        strip.send_pre_b = b;
    }
    strip
}

fn scale_kind(fields: Option<&ScaleFields>) -> Result<(u8, ScaleKind), String> {
    let Some(f) = fields else {
        return Ok((0, ScaleKind::Major));
    };
    let kind = match f.kind.as_deref() {
        None => ScaleKind::Major,
        Some(name) => {
            ScaleKind::from_name(name).ok_or_else(|| format!("escala desconocida '{name}'"))?
        }
    };
    Ok((f.root % 12, kind))
}

/// Construye el documento workstation según el kind; `None` si no aplica.
pub fn build_workstation(kind: &str, f: &WorkstationFields) -> Result<Option<EditorDoc>, String> {
    Ok(match kind {
        "scrubber" => {
            let mut doc = ScrubberDoc::default();
            if let Some(s) = &f.scrubber {
                if let Some(len) = s.len_beats {
                    doc.len_beats = len.max(1.0);
                }
                doc.seek(s.position_beats);
                if s.loop_region.is_some() {
                    doc.loop_region = s.loop_region;
                }
                if !s.cues.is_empty() {
                    doc.cues = s
                        .cues
                        .iter()
                        .map(|c| Cue {
                            beat: c.beat.max(0.0),
                            label: c.label.clone(),
                        })
                        .collect();
                }
                doc.playing = s.playing;
            }
            Some(EditorDoc::Scrubber(doc))
        }
        "rack" => {
            let mut doc = RackDoc::default();
            if let Some(r) = &f.rack {
                for (i, m) in r.macros.iter().take(8).enumerate() {
                    let mut rack_macro = RackMacro::new(&m.name, m.value);
                    for map in &m.mappings {
                        let curve = match map.curve.as_deref() {
                            None => MacroCurve::Linear,
                            Some(name) => MacroCurve::from_name(name)
                                .ok_or_else(|| format!("curva desconocida '{name}'"))?,
                        };
                        rack_macro.mappings.push(MacroMapping {
                            curve,
                            ..MacroMapping::new(&map.target, map.min, map.max)
                        });
                    }
                    doc.macros[i] = rack_macro;
                }
                if !r.chains.is_empty() {
                    doc.chains = r
                        .chains
                        .iter()
                        .map(|c| {
                            let mut chain =
                                RackChain::new(&c.name, hex(&c.color, Color::rgb(238, 106, 32)));
                            chain.gain = c.gain.clamp(0.0, 1.0);
                            chain.pan = c.pan.clamp(0.0, 1.0);
                            chain.mute = c.mute;
                            chain.solo = c.solo;
                            chain.devices = c
                                .devices
                                .iter()
                                .map(|d| DeviceCard {
                                    bypassed: d.bypassed,
                                    collapsed: d.collapsed,
                                    value: d.value.clamp(0.0, 1.0),
                                    ..DeviceCard::new(
                                        &d.name,
                                        &d.kind,
                                        hex(&d.color, Color::rgb(238, 106, 32)),
                                    )
                                })
                                .collect();
                            chain
                        })
                        .collect();
                    doc.selected_chain = Some(0);
                }
            }
            Some(EditorDoc::Rack(Box::new(doc)))
        }
        "device_browser" => {
            let mut doc = DeviceBrowserDoc::default();
            if let Some(s) = &f.shelves {
                if !s.shelves.is_empty() {
                    doc.shelves = s
                        .shelves
                        .iter()
                        .map(|shelf| {
                            Shelf::new(
                                &shelf.name,
                                shelf
                                    .items
                                    .iter()
                                    .map(|item| ShelfItem {
                                        tags: item.tags.clone(),
                                        favorite: item.favorite,
                                        ..ShelfItem::new(
                                            &item.name,
                                            &item.kind,
                                            hex(&item.color, Color::rgb(238, 106, 32)),
                                        )
                                    })
                                    .collect(),
                            )
                        })
                        .collect();
                    doc.selected = Some((0, 0));
                }
                doc.set_query(&s.query);
            }
            Some(EditorDoc::DeviceBrowser(doc))
        }
        "mixer" => {
            let mut doc = MixerDoc::default();
            if let Some(m) = &f.mixer {
                if !m.channels.is_empty() {
                    doc.channels = m
                        .channels
                        .iter()
                        .map(|c| strip(c, StripKind::Channel))
                        .collect();
                }
                if !m.returns.is_empty() {
                    doc.returns = m
                        .returns
                        .iter()
                        .map(|c| strip(c, StripKind::Return))
                        .collect();
                }
                if let Some(master) = &m.master {
                    doc.master = strip(master, StripKind::Master);
                }
                if let Some((a, b)) = &m.send_names {
                    doc.send_names = [a.clone(), b.clone()];
                }
            }
            Some(EditorDoc::MixerDesk(doc))
        }
        "sound_readout" => {
            let r = f.readout.as_ref();
            let format = match r.and_then(|r| r.format.as_deref()) {
                None => ValueFormat::LevelDb,
                Some(name) => ValueFormat::from_name(name)
                    .ok_or_else(|| format!("formato desconocido '{name}'"))?,
            };
            let mut doc = SoundReadoutDoc::new(
                r.and_then(|r| r.label.as_deref()).unwrap_or("LEVEL"),
                format,
            );
            if let Some(r) = r {
                doc.unit = r.unit.clone();
                if r.warn_above.is_some() {
                    doc.warn_above = r.warn_above;
                }
                if let Some(value) = r.value {
                    doc.push(value, 0.0);
                }
            }
            Some(EditorDoc::SoundReadout(doc))
        }
        "scale_menu" => {
            let (root, kind) = scale_kind(f.scale.as_ref())?;
            Some(EditorDoc::ScaleMenu(ScaleMenuDoc {
                root,
                kind,
                ..ScaleMenuDoc::default()
            }))
        }
        "note_edit_menu" => {
            let (root, kind) = scale_kind(f.scale.as_ref())?;
            let mut doc = NoteEditMenuDoc {
                root,
                kind,
                ..NoteEditMenuDoc::default()
            };
            if let Some(grid) = f.scale.as_ref().and_then(|s| s.grid_beats) {
                doc.grid_beats = grid.max(0.01);
            }
            Some(EditorDoc::NoteEditMenu(doc))
        }
        "note_find" => {
            let mode = match f.scale.as_ref().and_then(|s| s.find_mode.as_deref()) {
                None => NoteFindMode::SamePitch,
                Some(name) => NoteFindMode::from_name(name)
                    .ok_or_else(|| format!("modo de búsqueda desconocido '{name}'"))?,
            };
            Some(EditorDoc::NoteFind(NoteFindDoc {
                mode,
                ..NoteFindDoc::default()
            }))
        }
        _ => None,
    })
}
