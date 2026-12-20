//! Gesto de edición de piano roll/timeline/onda dentro del controlador:
//! clic añade, arrastrar mueve, borde redimensiona, secundario borra.

use crate::component::ComponentKind;
use crate::display::Rect;
use crate::draw_piano_roll::{piano_area, row_h};
use crate::draw_timeline::{timeline_area, track_h};
use crate::draw_waveform::wave_area;
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};

/// Qué se está arrastrando en un editor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum EditorDrag {
    MoveNote {
        idx: usize,
        grab_offset: f32,
    },
    ResizeNote {
        idx: usize,
    },
    MoveClip {
        track: usize,
        clip: usize,
        grab_offset: f32,
    },
    ResizeClip {
        track: usize,
        clip: usize,
    },
    SelectWave {
        anchor_secs: f32,
    },
    TrimStart,
    TrimEnd,
    StripKnob {
        control: crate::mixer::StripControl,
        start_y: f32,
        start_value: f32,
    },
    StripFader,
    EnvNode(crate::envelope::EnvNode),
    EqBand(usize),
    TransportBpm {
        start_y: f32,
        start_bpm: f64,
    },
    /// Cable fantasma del patchbay siguiendo al puntero.
    PatchGhost,
    /// Cuerpo de cable agarrado (selección / arrancar).
    PatchCable {
        idx: usize,
    },
    /// Arrastre genérico de aplicación (browser/device/número).
    App {
        start_x: f32,
        start_y: f32,
        start_value: f64,
    },
    /// Breakpoint de automatización arrastrado.
    AppPoint(usize),
    /// Tirador de curva de automatización arrastrado.
    AppCurve(usize),
}

const EDGE_PX: f32 = 7.0;

impl PanelController {
    pub(crate) fn editor_event(&mut self, id: &str, phase: GesturePhase) -> Vec<PanelEvent> {
        self.dirty = true;
        let value = self.panel.get_mut(id).map_or(0.5, |c| c.value);
        vec![PanelEvent {
            id: id.into(),
            value,
            phase,
        }]
    }

    /// Puntero abajo sobre un editor; `None` si el componente no lo es.
    pub(crate) fn editor_pointer_down(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        now_ms: u64,
    ) -> Option<Vec<PanelEvent>> {
        if let Some(events) = self.transport_pointer_down(id, cell, x, y, now_ms) {
            return Some(events);
        }
        if let Some(events) = self.patch_pointer_down(id, cell, x, y) {
            return Some(events);
        }
        if let Some(events) = self.app_pointer_down(id, cell, x, y, now_ms) {
            return Some(events);
        }
        if matches!(
            self.panel.get_mut(id).map(|c| c.kind),
            Some(ComponentKind::MixerStrip | ComponentKind::Envelope | ComponentKind::EqCurve)
        ) {
            return self.curve_pointer_down(id, cell, x, y);
        }
        let comp = self.panel.get_mut(id)?;
        match (&comp.kind, &mut comp.editor) {
            (ComponentKind::PianoRoll, Some(EditorDoc::PianoRoll(doc))) => {
                let area = piano_area(cell);
                if x < area.x || y < area.y {
                    return Some(Vec::new());
                }
                let beat = doc.view.x_to_beat(x - area.x);
                let rows = doc.high_midi - doc.low_midi + 1;
                let row = ((y - area.y) / row_h(cell, rows)).floor() as i32;
                let midi = (i32::from(doc.high_midi) - row)
                    .clamp(i32::from(doc.low_midi), i32::from(doc.high_midi))
                    as u8;
                self.editor_drag = Some(match doc.note_at(beat, midi) {
                    Some(idx) => {
                        let note = doc.notes[idx];
                        let edge_x = area.x + doc.view.beat_to_x(note.end_beats());
                        doc.selected = Some(idx);
                        if (x - edge_x).abs() <= EDGE_PX {
                            EditorDrag::ResizeNote { idx }
                        } else {
                            EditorDrag::MoveNote {
                                idx,
                                grab_offset: beat - note.start_beats,
                            }
                        }
                    }
                    None => {
                        let idx = doc.add_note(beat, midi, doc.view.snap_beats * 2.0, 0.85);
                        EditorDrag::ResizeNote { idx }
                    }
                });
                self.drag_id = Some(id.into());
                Some(self.editor_event(id, GesturePhase::Begin))
            }
            (ComponentKind::Timeline, Some(EditorDoc::Timeline(doc))) => {
                let area = timeline_area(cell);
                if x < area.x || y < area.y {
                    return Some(Vec::new());
                }
                let beat = doc.view.x_to_beat(x - area.x);
                let track = (((y - area.y) / track_h(cell, doc.tracks.len())).floor() as usize)
                    .min(doc.tracks.len().saturating_sub(1));
                let Some((track, clip)) = doc.clip_at(beat, track) else {
                    doc.selected = None;
                    return Some(self.editor_event(id, GesturePhase::Change));
                };
                let c = &doc.tracks[track].clips[clip];
                let edge_x = area.x + doc.view.beat_to_x(c.end_beats());
                let grab_offset = beat - c.start_beats;
                doc.selected = Some((track, clip));
                self.editor_drag = Some(if (x - edge_x).abs() <= EDGE_PX {
                    EditorDrag::ResizeClip { track, clip }
                } else {
                    EditorDrag::MoveClip {
                        track,
                        clip,
                        grab_offset,
                    }
                });
                self.drag_id = Some(id.into());
                Some(self.editor_event(id, GesturePhase::Begin))
            }
            (ComponentKind::Waveform, Some(EditorDoc::Waveform(doc))) => {
                let area = wave_area(cell);
                if y < area.y {
                    return Some(Vec::new());
                }
                let sec = doc.x_to_sec(x - area.x);
                let near = |s: f32| (x - (area.x + doc.sec_to_x(s))).abs() <= EDGE_PX;
                self.editor_drag = Some(if near(doc.trim.0) {
                    EditorDrag::TrimStart
                } else if near(doc.trim.1) {
                    EditorDrag::TrimEnd
                } else {
                    doc.select(sec, sec);
                    EditorDrag::SelectWave { anchor_secs: sec }
                });
                self.drag_id = Some(id.into());
                Some(self.editor_event(id, GesturePhase::Begin))
            }
            _ => None,
        }
    }

    /// Arrastre en curso sobre un editor.
    pub(crate) fn editor_pointer_move(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        if let Some(events) = self.transport_pointer_move(id, y, fine) {
            return Some(events);
        }
        if let Some(events) = self.patch_pointer_move(id, cell, x, y) {
            return Some(events);
        }
        if let Some(events) = self.app_pointer_move(id, cell, x, y, fine) {
            return Some(events);
        }
        let drag = self.editor_drag?;
        if matches!(
            drag,
            EditorDrag::StripKnob { .. }
                | EditorDrag::StripFader
                | EditorDrag::EnvNode(_)
                | EditorDrag::EqBand(_)
        ) {
            return self.curve_pointer_move(id, cell, x, y);
        }
        let comp = self.panel.get_mut(id)?;
        match (drag, &mut comp.editor) {
            (EditorDrag::MoveNote { idx, grab_offset }, Some(EditorDoc::PianoRoll(doc))) => {
                let area = piano_area(cell);
                let beat = doc.view.x_to_beat(x - area.x) - grab_offset;
                let rows = doc.high_midi - doc.low_midi + 1;
                let row = ((y - area.y) / row_h(cell, rows)).floor() as i32;
                let midi = (i32::from(doc.high_midi) - row)
                    .clamp(i32::from(doc.low_midi), i32::from(doc.high_midi))
                    as u8;
                doc.move_note(idx, beat, midi);
            }
            (EditorDrag::ResizeNote { idx }, Some(EditorDoc::PianoRoll(doc))) => {
                let area = piano_area(cell);
                doc.resize_note(idx, doc.view.x_to_beat(x - area.x));
            }
            (
                EditorDrag::MoveClip {
                    track,
                    clip,
                    grab_offset,
                },
                Some(EditorDoc::Timeline(doc)),
            ) => {
                let area = timeline_area(cell);
                let beat = doc.view.x_to_beat(x - area.x) - grab_offset;
                let to_track = (((y - area.y) / track_h(cell, doc.tracks.len())).floor() as usize)
                    .min(doc.tracks.len().saturating_sub(1));
                doc.move_clip(track, clip, beat, to_track);
                if let Some((t, c)) = doc.selected {
                    self.editor_drag = Some(EditorDrag::MoveClip {
                        track: t,
                        clip: c,
                        grab_offset,
                    });
                }
            }
            (EditorDrag::ResizeClip { track, clip }, Some(EditorDoc::Timeline(doc))) => {
                let area = timeline_area(cell);
                doc.resize_clip(track, clip, doc.view.x_to_beat(x - area.x));
            }
            (EditorDrag::SelectWave { anchor_secs }, Some(EditorDoc::Waveform(doc))) => {
                let area = wave_area(cell);
                doc.select(anchor_secs, doc.x_to_sec(x - area.x));
            }
            (EditorDrag::TrimStart, Some(EditorDoc::Waveform(doc))) => {
                let area = wave_area(cell);
                doc.set_trim_start(doc.x_to_sec(x - area.x));
            }
            (EditorDrag::TrimEnd, Some(EditorDoc::Waveform(doc))) => {
                let area = wave_area(cell);
                doc.set_trim_end(doc.x_to_sec(x - area.x));
            }
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }
}
