//! Gesto/teclado/rueda de campos y displays en vivo en el controlador:
//! scrub y tecleo (parameter), press-drag (slider/range), menú
//! (select), pads con velocity por posición y choke al golpear.

use crate::component::ComponentKind;
use crate::display::Rect;
use crate::draw_fields::{field_rect, select_row_rect};
use crate::draw_live::pad_grid_rect;
use crate::editor_input::EditorDrag;
use crate::editors::EditorDoc;
use crate::fields::FieldKind;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};

fn inside(r: Rect, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

impl PanelController {
    fn field_sync(&mut self, id: &str, phase: GesturePhase) -> Vec<PanelEvent> {
        if let Some(comp) = self.panel.get_mut(id) {
            if let Some(EditorDoc::Field(doc)) = &comp.editor {
                comp.value = doc.event_value();
            }
        }
        self.editor_event(id, phase)
    }
    fn field_begin(&mut self, id: &str, x: f32, y: f32, start_value: f64) -> Vec<PanelEvent> {
        self.editor_drag = Some(EditorDrag::App {
            start_x: x,
            start_y: y,
            start_value,
        });
        self.drag_id = Some(id.into());
        self.field_sync(id, GesturePhase::Begin)
    }

    pub(crate) fn field_pointer_down(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        now_ms: u64,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        match (&comp.kind, &mut comp.editor) {
            (_, Some(EditorDoc::Field(doc))) => {
                // Menú de select abierto: la fila manda.
                if doc.kind == FieldKind::Select && doc.open {
                    for i in 0..doc.options.len() {
                        if inside(select_row_rect(cell, i), x, y) {
                            doc.selected = i;
                            doc.highlighted = i;
                            doc.open = false;
                            return Some(self.field_sync(id, GesturePhase::Change));
                        }
                    }
                    doc.open = false;
                    return Some(self.field_sync(id, GesturePhase::Change));
                }
                let rect = field_rect(cell);
                if !inside(rect, x, y) {
                    return Some(Vec::new());
                }
                let t = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
                match doc.kind {
                    FieldKind::Parameter => {
                        let double = self.last_click.as_ref().is_some_and(|(last, ms)| {
                            last == id
                                && now_ms.saturating_sub(*ms) <= crate::interactive::DOUBLE_CLICK_MS
                        });
                        if double {
                            doc.begin_edit();
                            self.last_click = None;
                            return Some(self.field_sync(id, GesturePhase::Change));
                        }
                        self.last_click = Some((id.into(), now_ms));
                        let start = doc.value;
                        Some(self.field_begin(id, x, y, start))
                    }
                    FieldKind::Slider | FieldKind::Range => {
                        doc.press(t);
                        let start = if doc.kind == FieldKind::Range {
                            if (doc.lo - doc.value).abs() < (doc.hi - doc.value).abs() {
                                doc.lo
                            } else {
                                doc.hi
                            }
                        } else {
                            doc.value
                        };
                        Some(self.field_begin(id, x, y, start))
                    }
                    FieldKind::ValueDisplay => Some(Vec::new()),
                    _ => {
                        doc.press(t);
                        Some(self.field_sync(id, GesturePhase::Change))
                    }
                }
            }
            (ComponentKind::PadGrid, Some(EditorDoc::PadGrid(doc))) => {
                let rows = doc.rows();
                let hit = (0..doc.pads.len())
                    .find(|&i| inside(pad_grid_rect(cell, doc.cols, rows, i), x, y));
                let Some(idx) = hit else {
                    return Some(Vec::new());
                };
                let rect = pad_grid_rect(cell, doc.cols, rows, idx);
                // Velocity por posición: abajo golpea más fuerte.
                let velocity = 0.45 + 0.55 * ((y - rect.y) / rect.h).clamp(0.0, 1.0);
                doc.strike(idx, velocity);
                if let Some(comp) = self.panel.get_mut(id) {
                    comp.value = velocity;
                    comp.aux = idx as f32;
                }
                self.editor_drag = Some(EditorDrag::App {
                    start_x: x,
                    start_y: y,
                    start_value: idx as f64,
                });
                self.drag_id = Some(id.into());
                Some(self.editor_event(id, GesturePhase::Begin))
            }
            (_, Some(EditorDoc::Spectrum(_) | EditorDoc::Tuner(_))) => Some(Vec::new()),
            _ => None,
        }
    }

    pub(crate) fn field_pointer_move(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        let EditorDrag::App {
            start_x,
            start_y,
            start_value,
        } = self.editor_drag?
        else {
            return None;
        };
        let comp = self.panel.get_mut(id)?;
        match &mut comp.editor {
            Some(EditorDoc::Field(doc))
                if matches!(
                    doc.kind,
                    FieldKind::Parameter | FieldKind::Slider | FieldKind::Range
                ) =>
            {
                if doc.kind == FieldKind::Slider {
                    let rect = field_rect(cell);
                    let t = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
                    doc.press(t);
                } else {
                    doc.drag(start_value, x - start_x, y - start_y, fine);
                }
                Some(self.field_sync(id, GesturePhase::Change))
            }
            Some(EditorDoc::PadGrid(doc)) => {
                let rows = doc.rows();
                let hit = (0..doc.pads.len())
                    .find(|&i| inside(pad_grid_rect(cell, doc.cols, rows, i), x, y));
                if let Some(idx) = hit {
                    if idx as f64 != start_value {
                        let rect = pad_grid_rect(cell, doc.cols, rows, idx);
                        let velocity = 0.45 + 0.55 * ((y - rect.y) / rect.h).clamp(0.0, 1.0);
                        doc.strike(idx, velocity);
                        self.editor_drag = Some(EditorDrag::App {
                            start_x: x,
                            start_y: y,
                            start_value: idx as f64,
                        });
                        if let Some(comp) = self.panel.get_mut(id) {
                            comp.value = velocity;
                            comp.aux = idx as f32;
                        }
                        return Some(self.editor_event(id, GesturePhase::Change));
                    }
                }
                Some(Vec::new())
            }
            _ => None,
        }
    }

    pub(crate) fn field_pointer_up(&mut self, id: &str) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        match &mut comp.editor {
            Some(EditorDoc::PadGrid(doc)) => {
                doc.release_all();
                comp.value = 0.0;
                Some(self.editor_event(id, GesturePhase::End))
            }
            Some(EditorDoc::Field(_)) => Some(self.field_sync(id, GesturePhase::End)),
            _ => None,
        }
    }

    pub(crate) fn field_key(
        &mut self,
        id: &str,
        key_name: &str,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        match &mut comp.editor {
            Some(EditorDoc::Field(doc)) => {
                doc.key(key_name, fine);
                Some(self.field_sync(id, GesturePhase::Change))
            }
            Some(EditorDoc::PadGrid(doc)) => {
                if doc.key(key_name) {
                    let idx = doc.focused;
                    comp.aux = idx as f32;
                    comp.value = doc.pads[idx].velocity;
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            _ => None,
        }
    }

    pub(crate) fn field_wheel(
        &mut self,
        id: &str,
        notches: f32,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        let Some(EditorDoc::Field(doc)) = &mut comp.editor else {
            return None;
        };
        let dir = if notches > 0.0 {
            "ArrowUp"
        } else {
            "ArrowDown"
        };
        doc.key(dir, fine);
        Some(self.field_sync(id, GesturePhase::Change))
    }

    /// Avanza displays en vivo: caída de picos del espectro.
    pub fn tick_live(&mut self, dt_s: f32) -> bool {
        let mut moved = false;
        for comp in self.panel.rows.iter_mut().flatten() {
            if let Some(EditorDoc::Spectrum(doc)) = &mut comp.editor {
                moved |= doc.tick(dt_s);
            }
        }
        if moved {
            self.dirty = true;
        }
        moved
    }
}
