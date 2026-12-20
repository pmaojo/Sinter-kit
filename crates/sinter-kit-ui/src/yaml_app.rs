//! Documentos de la capa aplicación en YAML: sesión, automation,
//! browser, presets, menú, diálogo, dropdown, número y device chain
//! declarados compilan al mismo modelo que el DSL Rust.

use crate::app_automation::{AutomationLaneDoc, AutomationPoint};
use crate::app_browser::{BrowserDoc, BrowserKind, BrowserNode, PresetItem, PresetListDoc};
use crate::app_controls::{ContextMenuDoc, DialogDoc, DropdownDoc, MenuItem};
use crate::app_device::{DeviceCard, DeviceChainDoc};
use crate::app_number::NumberFieldDoc;
use crate::app_session::{ClipState, SessionClip, SessionGridDoc, SessionTrack};
use crate::color::Color;
use crate::editors::EditorDoc;
use crate::yaml_app_fields::*;

fn hex(value: &Option<String>, fallback: Color) -> Color {
    value
        .as_deref()
        .and_then(Color::from_hex)
        .unwrap_or(fallback)
}

fn clip_state(name: &str) -> Result<ClipState, String> {
    match name {
        "" | "stopped" => Ok(ClipState::Stopped),
        "queued" => Ok(ClipState::Queued),
        "playing" => Ok(ClipState::Playing),
        "queued_stop" => Ok(ClipState::QueuedStop),
        "recording" => Ok(ClipState::Recording),
        other => Err(format!(
            "estado de clip desconocido '{other}' (stopped|queued|playing|queued_stop|recording)"
        )),
    }
}

/// Construye el documento de aplicación según el kind; `None` si no aplica.
pub fn build_app(kind: &str, f: &AppFields) -> Result<Option<EditorDoc>, String> {
    Ok(match kind {
        "session_grid" => {
            let Some(s) = &f.session else {
                return Ok(Some(EditorDoc::SessionGrid(SessionGridDoc::default())));
            };
            let scenes = if s.scenes.is_empty() {
                (1..=4).map(|i| format!("SCENE {i}")).collect()
            } else {
                s.scenes.clone()
            };
            let mut tracks = Vec::new();
            for t in &s.tracks {
                let mut track = SessionTrack::new(
                    &t.name,
                    hex(&t.color, Color::rgb(238, 106, 32)),
                    scenes.len(),
                );
                track.muted = t.muted;
                track.solo = t.solo;
                track.armed = t.armed;
                track.level = t.level.clamp(0.0, 1.0);
                for (i, clip) in t.clips.iter().enumerate().take(scenes.len()) {
                    if let Some(c) = clip {
                        track.clips[i] = Some(SessionClip {
                            name: c.name.clone(),
                            len_bars: c.len_bars.max(0.25),
                            state: clip_state(&c.state)?,
                            progress: c.progress.clamp(0.0, 1.0),
                        });
                    }
                }
                tracks.push(track);
            }
            let mut doc = SessionGridDoc::new(tracks, scenes);
            doc.blink_on = s.blink_on;
            Some(EditorDoc::SessionGrid(doc))
        }
        "automation_lane" => {
            let Some(a) = &f.automation else {
                return Ok(Some(
                    EditorDoc::AutomationLane(AutomationLaneDoc::default()),
                ));
            };
            let mut doc = AutomationLaneDoc::new(
                if a.param.is_empty() {
                    "param"
                } else {
                    &a.param
                },
                a.len_beats,
            );
            for p in &a.points {
                if p.len() < 2 {
                    return Err("punto de automatización sin [beat, valor]".into());
                }
                let mut point = AutomationPoint::new(p[0], p[1]);
                point.curve = p.get(2).copied().unwrap_or(0.0).clamp(-1.0, 1.0);
                doc.points.push(point);
            }
            doc.points
                .sort_by(|x, y| x.beat.partial_cmp(&y.beat).unwrap());
            doc.playhead_beat = a.playhead.unwrap_or(-1.0);
            doc.hover = a.hover;
            Some(EditorDoc::AutomationLane(doc))
        }
        "browser" => {
            let Some(b) = &f.browser else {
                return Ok(Some(EditorDoc::Browser(BrowserDoc::default())));
            };
            let mut nodes = Vec::new();
            for n in &b.nodes {
                let kind = if n.kind.is_empty() {
                    BrowserKind::Folder
                } else {
                    BrowserKind::from_name(&n.kind)
                        .ok_or_else(|| format!("tipo de nodo desconocido '{}'", n.kind))?
                };
                let mut node = BrowserNode::new(&n.name, kind, n.depth);
                if let Some(expanded) = n.expanded {
                    node.expanded = expanded;
                }
                nodes.push(node);
            }
            Some(EditorDoc::Browser(BrowserDoc {
                nodes,
                query: b.query.clone(),
                selected: b.selected,
                scroll: 0,
                drag_node: None,
                drag_pos: (0.0, 0.0),
                dragging: false,
            }))
        }
        "preset_list" => {
            let Some(p) = &f.preset_list else {
                return Ok(Some(EditorDoc::PresetList(PresetListDoc::default())));
            };
            Some(EditorDoc::PresetList(PresetListDoc {
                presets: p
                    .presets
                    .iter()
                    .map(|x| PresetItem {
                        name: x.name.clone(),
                        category: x.category.clone(),
                        favorite: x.favorite,
                    })
                    .collect(),
                category: p.category.clone(),
                selected: p.selected,
                scroll: 0,
            }))
        }
        "context_menu" => {
            let Some(m) = &f.context_menu else {
                return Ok(Some(EditorDoc::ContextMenu(ContextMenuDoc::default())));
            };
            Some(EditorDoc::ContextMenu(ContextMenuDoc {
                items: m
                    .items
                    .iter()
                    .map(|i| {
                        if i.separator {
                            MenuItem::separator()
                        } else {
                            MenuItem {
                                label: i.label.clone(),
                                shortcut: i.shortcut.clone(),
                                enabled: !i.disabled,
                                checked: i.checked,
                                separator: false,
                            }
                        }
                    })
                    .collect(),
                open: m.open,
                highlighted: m.highlighted,
                last_action: None,
            }))
        }
        "modal_dialog" => {
            let Some(d) = &f.dialog else {
                return Ok(Some(EditorDoc::ModalDialog(DialogDoc::default())));
            };
            Some(EditorDoc::ModalDialog(DialogDoc {
                title: d.title.clone(),
                message: d.message.clone(),
                buttons: if d.buttons.is_empty() {
                    vec!["OK".into()]
                } else {
                    d.buttons.clone()
                },
                open: d.open,
                focused: d.focused,
                result: None,
            }))
        }
        "dropdown" => {
            let Some(d) = &f.dropdown else {
                return Ok(Some(EditorDoc::Dropdown(DropdownDoc::default())));
            };
            Some(EditorDoc::Dropdown(DropdownDoc {
                selected: d.selected.min(d.options.len().saturating_sub(1)),
                highlighted: d.selected.min(d.options.len().saturating_sub(1)),
                options: d.options.clone(),
                open: d.open,
            }))
        }
        "number_field" => {
            let Some(n) = &f.number else {
                return Ok(Some(EditorDoc::NumberField(NumberFieldDoc::default())));
            };
            let mut doc = NumberFieldDoc::new(n.value, n.min, n.max, n.step, &n.unit);
            doc.decimals = n.decimals;
            Some(EditorDoc::NumberField(doc))
        }
        "device_chain" => {
            if f.devices.is_empty() {
                return Ok(Some(EditorDoc::DeviceChain(DeviceChainDoc::default())));
            }
            Some(EditorDoc::DeviceChain(DeviceChainDoc {
                devices: f
                    .devices
                    .iter()
                    .map(|d| DeviceCard {
                        bypassed: d.bypassed,
                        collapsed: d.collapsed,
                        value: d.value.clamp(0.0, 1.0),
                        ..DeviceCard::new(&d.name, &d.kind, hex(&d.color, Color::rgb(238, 106, 32)))
                    })
                    .collect(),
                selected: Some(0),
                drag_device: None,
                drag_pos: (0.0, 0.0),
                dragging: false,
            }))
        }
        _ => None,
    })
}
