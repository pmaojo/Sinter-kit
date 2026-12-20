//! Gesto de mixer strip, envolvente y EQ dentro del controlador:
//! knobs del strip por arrastre vertical, fader absoluto, mute/solo
//! al clic, nodos de curva arrastrados y Q con rueda.

use crate::component::ComponentKind;
use crate::display::Rect;
use crate::draw_curves::{
    curve_area, db_to_y, env_to_px, freq_to_x, px_to_env, x_to_freq, y_to_db,
};
use crate::draw_mixer::strip_zones;
use crate::draw_piano_roll::{piano_area, row_h};
use crate::draw_timeline::{timeline_area, track_h};
use crate::draw_waveform::wave_area;
use crate::editor_input::EditorDrag;
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};
use crate::mixer::StripControl;

const NODE_PX: f32 = 16.0;

impl PanelController {
    /// Puntero abajo sobre strip/curvas; `None` si no es de esta familia.
    pub(crate) fn curve_pointer_down(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        match (&comp.kind, &mut comp.editor) {
            (ComponentKind::MixerStrip, Some(EditorDoc::Mixer(ch))) => {
                let hit = strip_zones(cell)
                    .into_iter()
                    .find(|(_, z)| x >= z.x && x <= z.x + z.w && y >= z.y && y <= z.y + z.h);
                let Some((control, zone)) = hit else {
                    return Some(Vec::new());
                };
                match control {
                    StripControl::Mute | StripControl::Solo => {
                        ch.toggle(control);
                        return Some(self.editor_event(id, GesturePhase::Change));
                    }
                    StripControl::Fader => {
                        let top = cell.y + 326.0;
                        let bottom = cell.y + 542.0;
                        ch.fader = ((bottom - y) / (bottom - top)).clamp(0.0, 1.0);
                        self.editor_drag = Some(EditorDrag::StripFader);
                    }
                    _ => {
                        self.editor_drag = Some(EditorDrag::StripKnob {
                            control,
                            start_y: y,
                            start_value: ch.get(control),
                        });
                        let _ = zone;
                    }
                }
                self.drag_id = Some(id.into());
                Some(self.editor_event(id, GesturePhase::Begin))
            }
            (ComponentKind::Envelope, Some(EditorDoc::Envelope(doc))) => {
                let area = curve_area(cell);
                let hit = doc.nodes().into_iter().find(|(_, t, level)| {
                    let p = env_to_px(area, doc, *t, *level);
                    (x - p.x).hypot(y - p.y) <= NODE_PX
                });
                let Some((node, _, _)) = hit else {
                    return Some(Vec::new());
                };
                doc.selected = Some(node);
                self.editor_drag = Some(EditorDrag::EnvNode(node));
                self.drag_id = Some(id.into());
                Some(self.editor_event(id, GesturePhase::Begin))
            }
            (ComponentKind::EqCurve, Some(EditorDoc::Eq(doc))) => {
                let area = curve_area(cell);
                let hit = doc.bands.iter().enumerate().find(|(_, band)| {
                    let gain = if band.kind == crate::eq::BandKind::HighPass {
                        doc.response_db(band.freq)
                    } else {
                        band.gain_db
                    };
                    let px = freq_to_x(area, band.freq);
                    let py = db_to_y(area, doc, gain);
                    (x - px).hypot(y - py) <= NODE_PX
                });
                let Some((idx, _)) = hit else {
                    return Some(Vec::new());
                };
                doc.selected = Some(idx);
                self.editor_drag = Some(EditorDrag::EqBand(idx));
                self.drag_id = Some(id.into());
                Some(self.editor_event(id, GesturePhase::Begin))
            }
            _ => None,
        }
    }

    /// Arrastre en curso sobre strip/curvas.
    pub(crate) fn curve_pointer_move(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
    ) -> Option<Vec<PanelEvent>> {
        let drag = self.editor_drag?;
        let comp = self.panel.get_mut(id)?;
        match (drag, &mut comp.editor) {
            (
                EditorDrag::StripKnob {
                    control,
                    start_y,
                    start_value,
                },
                Some(EditorDoc::Mixer(ch)),
            ) => {
                // 170 px de recorrido completo, como el knob de Guitar Studio.
                ch.set(control, start_value + (start_y - y) / 170.0);
            }
            (EditorDrag::StripFader, Some(EditorDoc::Mixer(ch))) => {
                let top = cell.y + 326.0;
                let bottom = cell.y + 542.0;
                ch.fader = ((bottom - y) / (bottom - top)).clamp(0.0, 1.0);
            }
            (EditorDrag::EnvNode(node), Some(EditorDoc::Envelope(doc))) => {
                let area = curve_area(cell);
                let (t, level) = px_to_env(area, doc, x, y);
                doc.drag_node(node, t, level);
            }
            (EditorDrag::EqBand(idx), Some(EditorDoc::Eq(doc))) => {
                let area = curve_area(cell);
                doc.drag_band(idx, x_to_freq(area, x), y_to_db(area, doc, y));
            }
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }

    /// Rueda sobre EQ: ajusta Q de la banda seleccionada o bajo el cursor.
    pub(crate) fn curve_wheel(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        notches: f32,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        let Some(EditorDoc::Eq(doc)) = &mut comp.editor else {
            return None;
        };
        let area = curve_area(cell);
        let freq = x_to_freq(area, x);
        let idx = doc.selected.or_else(|| {
            doc.bands
                .iter()
                .enumerate()
                .min_by_key(|(_, b)| ((b.freq.log10() - freq.log10()).abs() * 1000.0) as i32)
                .map(|(i, _)| i)
        })?;
        doc.adjust_q(idx, if notches > 0.0 { 1.15 } else { 1.0 / 1.15 });
        Some(self.editor_event(id, GesturePhase::Change))
    }
    /// Clic secundario: borra nota/clip bajo el puntero.
    pub fn pointer_down_secondary(&mut self, x: f32, y: f32) -> Vec<PanelEvent> {
        let Some(id) = self.hit(x, y) else {
            return Vec::new();
        };
        let Some(cell) = self.rect_of_pub(&id) else {
            return Vec::new();
        };
        let Some(comp) = self.panel.get_mut(&id) else {
            return Vec::new();
        };
        let deleted = match &mut comp.editor {
            Some(EditorDoc::PianoRoll(doc)) => {
                let area = piano_area(cell);
                let beat = doc.view.x_to_beat(x - area.x);
                let rows = doc.high_midi - doc.low_midi + 1;
                let row = ((y - area.y) / row_h(cell, rows)).floor() as i32;
                let midi = (i32::from(doc.high_midi) - row)
                    .clamp(i32::from(doc.low_midi), i32::from(doc.high_midi))
                    as u8;
                doc.note_at(beat, midi)
                    .is_some_and(|idx| doc.delete_note(idx))
            }
            Some(EditorDoc::Timeline(doc)) => {
                let area = timeline_area(cell);
                let beat = doc.view.x_to_beat(x - area.x);
                let track = (((y - area.y) / track_h(cell, doc.tracks.len())).floor() as usize)
                    .min(doc.tracks.len().saturating_sub(1));
                doc.clip_at(beat, track)
                    .is_some_and(|(t, c)| doc.delete_clip(t, c))
            }
            _ => false,
        };
        if deleted {
            self.editor_event(&id, GesturePhase::Change)
        } else {
            Vec::new()
        }
    }

    /// Rueda sobre un editor: zoom centrado en el puntero.
    pub(crate) fn editor_wheel(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        notches: f32,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        if let Some(events) = self.transport_wheel(id, cell, x, y, notches, fine) {
            return Some(events);
        }
        if let Some(events) = self.field_wheel(id, notches, fine) {
            return Some(events);
        }
        if let Some(events) = self.app_wheel(id, cell, notches, fine) {
            return Some(events);
        }
        if matches!(
            self.panel.get_mut(id).map(|c| c.kind),
            Some(ComponentKind::EqCurve)
        ) {
            return self.curve_wheel(id, cell, x, notches);
        }
        let comp = self.panel.get_mut(id)?;
        let factor = if notches > 0.0 { 1.2 } else { 1.0 / 1.2 };
        match &mut comp.editor {
            Some(EditorDoc::PianoRoll(doc)) => {
                let area = piano_area(cell);
                let anchor = doc.view.x_to_beat(x - area.x);
                doc.view.zoom_at(anchor, factor);
            }
            Some(EditorDoc::Timeline(doc)) => {
                let area = timeline_area(cell);
                let anchor = doc.view.x_to_beat(x - area.x);
                doc.view.zoom_at(anchor, factor);
            }
            Some(EditorDoc::Waveform(doc)) => {
                let area = wave_area(cell);
                let anchor = doc.x_to_sec(x - area.x);
                doc.zoom_at(anchor, factor);
            }
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }
}

#[cfg(test)]
#[path = "curve_tests.rs"]
mod curve_tests;
