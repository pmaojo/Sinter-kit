//! Gesto y teclado de la familia workstation: scrubber, lane de
//! velocidad del piano roll, rack, estanterías, mesa y menús de
//! notas. El estado vive en los documentos; aquí solo se traduce
//! puntero/tecla a sus métodos.

use crate::component::ComponentKind;
use crate::display::Rect;
use crate::draw_mixer_full::mixer_strip_zone;
use crate::draw_note_menu::{menu_rows_area, MENU_ROW_H};
use crate::draw_piano_roll::velocity_lane_area;
use crate::draw_rack::{chain_zone, macro_zone};
use crate::draw_shelves::shelf_item_zone;
use crate::draw_workstation::scrub_area;
use crate::editor_input::EditorDrag;
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};

fn inside(r: Rect, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

impl PanelController {
    fn ws_begin(&mut self, id: &str, drag: EditorDrag) -> Vec<PanelEvent> {
        self.editor_drag = Some(drag);
        self.drag_id = Some(id.into());
        self.editor_event(id, GesturePhase::Begin)
    }

    /// Puntero abajo; `None` si el componente no es de la familia
    /// (o es piano roll fuera del lane de velocidad).
    pub(crate) fn workstation_pointer_down(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        match (&comp.kind, &mut comp.editor) {
            (ComponentKind::PianoRoll, Some(EditorDoc::PianoRoll(doc))) => {
                let lane = velocity_lane_area(cell);
                if !doc.velocity_lane || !inside(lane, x, y) {
                    return None;
                }
                let beat = doc.view.x_to_beat(x - lane.x);
                let idx = doc.velocity_note_at(beat)?;
                let velocity = 1.0 - (y - lane.y) / lane.h;
                doc.set_velocity(idx, velocity);
                Some(self.ws_begin(id, EditorDrag::VelocityNote { idx }))
            }
            (ComponentKind::Scrubber, Some(EditorDoc::Scrubber(doc))) => {
                let area = scrub_area(cell);
                if inside(area, x, y) {
                    doc.seek_fraction((x - area.x) / area.w);
                }
                doc.grab(y);
                Some(self.ws_begin(id, EditorDrag::Scrub { start_x: x }))
            }
            (ComponentKind::Rack, Some(EditorDoc::Rack(doc))) => {
                for i in 0..8 {
                    if inside(macro_zone(cell, i), x, y) {
                        doc.selected_macro = i;
                        let start_value = doc.macros[i].value;
                        return Some(self.ws_begin(
                            id,
                            EditorDrag::RackMacro {
                                idx: i,
                                start_y: y,
                                start_value,
                            },
                        ));
                    }
                }
                let chains = doc.chains.len();
                for i in 0..chains {
                    let zone = chain_zone(cell, i, chains);
                    if inside(zone, x, y) {
                        doc.selected_chain = Some(i);
                        if inside(
                            Rect::new(zone.x + zone.w - 92.0, zone.y + 8.0, 40.0, 20.0),
                            x,
                            y,
                        ) {
                            doc.toggle_chain_mute(i);
                        } else if inside(
                            Rect::new(zone.x + zone.w - 46.0, zone.y + 8.0, 40.0, 20.0),
                            x,
                            y,
                        ) {
                            doc.toggle_chain_solo(i);
                        } else if y > zone.y + 32.0 {
                            // Tarjeta de dispositivo: bypass al clic.
                            let mut cx = zone.x + 12.0;
                            for d in 0..doc.chains[i].devices.len() {
                                let w = doc.chains[i].devices[d].width().min(170.0);
                                if x >= cx && x <= cx + w {
                                    doc.toggle_device_bypass(i, d);
                                    break;
                                }
                                cx += w + 10.0;
                            }
                        }
                        return Some(self.editor_event(id, GesturePhase::Change));
                    }
                }
                Some(Vec::new())
            }
            (ComponentKind::DeviceBrowser, Some(EditorDoc::DeviceBrowser(doc))) => {
                for (row, (shelf, items)) in doc.visible().iter().enumerate() {
                    for (col, &item) in items.iter().enumerate() {
                        if inside(shelf_item_zone(cell, row, col), x, y) {
                            doc.select(*shelf, item);
                            doc.drag_item = Some((*shelf, item));
                            doc.drag_pos = (x, y);
                            doc.dragging = false;
                            return Some(self.ws_begin(id, EditorDrag::ShelfDrag));
                        }
                    }
                }
                Some(Vec::new())
            }
            (ComponentKind::Mixer, Some(EditorDoc::MixerDesk(doc))) => {
                let strips = doc.strips().len();
                for i in 0..strips {
                    let zone = mixer_strip_zone(cell, i, strips);
                    if inside(zone, x, y) {
                        doc.selected = i;
                        if inside(
                            Rect::new(zone.x + 10.0, zone.y + zone.h - 64.0, 38.0, 22.0),
                            x,
                            y,
                        ) {
                            if let Some(s) = doc.strip_mut(i) {
                                s.mute = !s.mute;
                            }
                            return Some(self.editor_event(id, GesturePhase::Change));
                        }
                        if inside(
                            Rect::new(zone.x + zone.w - 48.0, zone.y + zone.h - 64.0, 38.0, 22.0),
                            x,
                            y,
                        ) {
                            if let Some(s) = doc.strip_mut(i) {
                                s.solo = !s.solo;
                            }
                            return Some(self.editor_event(id, GesturePhase::Change));
                        }
                        return Some(self.ws_begin(id, EditorDrag::MixerFader { idx: i }));
                    }
                }
                Some(Vec::new())
            }
            (ComponentKind::ScaleMenu, Some(EditorDoc::ScaleMenu(doc))) => {
                let area = menu_rows_area(cell);
                if inside(area, x, y) {
                    doc.choose(((y - area.y) / MENU_ROW_H) as usize);
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            (ComponentKind::NoteEditMenu, Some(EditorDoc::NoteEditMenu(doc))) => {
                let area = menu_rows_area(cell);
                if inside(area, x, y) {
                    let idx = ((y - area.y) / MENU_ROW_H) as usize;
                    if let Some(op) = doc.ops().get(idx) {
                        doc.highlighted = idx;
                        doc.last_op = Some(op.label());
                    }
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            (ComponentKind::NoteFind, Some(EditorDoc::NoteFind(doc))) => {
                let area = menu_rows_area(cell);
                if inside(area, x, y) {
                    let idx = ((y - area.y) / MENU_ROW_H) as usize;
                    if let Some(mode) = crate::note_menu::NoteFindMode::ALL.get(idx) {
                        doc.mode = *mode;
                    }
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            (ComponentKind::SoundReadout, Some(EditorDoc::SoundReadout(doc))) => {
                doc.reset_peak();
                Some(self.editor_event(id, GesturePhase::Change))
            }
            _ => None,
        }
    }

    /// Arrastre en curso de la familia.
    pub(crate) fn workstation_pointer_move(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        let drag = self.editor_drag?;
        let comp = self.panel.get_mut(id)?;
        match (drag, &mut comp.editor) {
            (EditorDrag::VelocityNote { .. }, Some(EditorDoc::PianoRoll(doc))) => {
                let lane = velocity_lane_area(cell);
                let beat = doc.view.x_to_beat(x - lane.x);
                if let Some(idx) = doc.velocity_note_at(beat) {
                    let velocity = 1.0 - (y - lane.y) / lane.h;
                    doc.set_velocity(idx, velocity);
                    self.editor_drag = Some(EditorDrag::VelocityNote { idx });
                }
            }
            (EditorDrag::Scrub { start_x }, Some(EditorDoc::Scrubber(doc))) => {
                let area = scrub_area(cell);
                doc.drag(x - start_x, y, area.w);
            }
            (
                EditorDrag::RackMacro {
                    idx,
                    start_y,
                    start_value,
                },
                Some(EditorDoc::Rack(doc)),
            ) => {
                let scale = if fine { 0.0015 } else { 0.005 };
                doc.set_macro(idx, start_value + (start_y - y) * scale);
            }
            (EditorDrag::ShelfDrag, Some(EditorDoc::DeviceBrowser(doc))) => {
                doc.drag_pos = (x, y);
                doc.dragging = true;
            }
            (EditorDrag::MixerFader { idx }, Some(EditorDoc::MixerDesk(doc))) => {
                let strips = doc.strips().len();
                let zone = mixer_strip_zone(cell, idx, strips);
                let track_y = zone.y + 110.0;
                let track_h = zone.h - 190.0;
                if let Some(strip) = doc.strip_mut(idx) {
                    strip.fader = (1.0 - (y - track_y) / track_h).clamp(0.0, 1.0);
                }
            }
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }

    /// Al soltar: limpia scrub y fantasma de estantería.
    pub(crate) fn workstation_pointer_up(&mut self, id: &str) {
        if let Some(comp) = self.panel.get_mut(id) {
            match &mut comp.editor {
                Some(EditorDoc::Scrubber(doc)) => doc.release(),
                Some(EditorDoc::DeviceBrowser(doc)) => {
                    doc.dragging = false;
                    doc.drag_item = None;
                }
                _ => {}
            }
        }
    }
}
