//! Arrastre, hover y tick de la capa aplicación.

use crate::display::Rect;
use crate::draw_app_automation::{automation_area, automation_at};
use crate::draw_app_controls::{dropdown_list_rect, menu_list_rect, MENU_ROW_H};
use crate::draw_app_device::device_card_rects;
use crate::editor_input::EditorDrag;
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};

fn inside(r: Rect, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

impl PanelController {
    /// Arrastre en curso sobre un componente de aplicación.
    pub(crate) fn app_pointer_move(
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
            (EditorDrag::AppPoint(idx), Some(EditorDoc::AutomationLane(doc))) => {
                let area = automation_area(cell);
                let (beat, value) = automation_at(area, doc, x, y);
                doc.move_point(idx, beat, value);
                doc.hover = Some((beat, doc.value_at(beat)));
            }
            (EditorDrag::AppCurve(idx), Some(EditorDoc::AutomationLane(doc))) => {
                // La curva sigue al tirador: valor en el punto medio.
                let area = automation_area(cell);
                let (a, b) = (doc.points[idx], doc.points[idx + 1]);
                let mid = (a.beat + b.beat) / 2.0;
                let (_, value) = automation_at(area, doc, x, y);
                let linear = (a.value + b.value) / 2.0;
                let span = (b.value - a.value).abs().max(0.05);
                let curve = ((linear - value) / span * 2.0).clamp(-1.0, 1.0);
                doc.set_curve(idx, if a.value <= b.value { curve } else { -curve });
                doc.hover = Some((mid, doc.value_at(mid)));
            }
            (
                EditorDrag::App {
                    start_x,
                    start_y,
                    start_value,
                },
                Some(EditorDoc::Browser(doc)),
            ) => {
                doc.drag_pos = (x, y);
                doc.dragging = (x - start_x).hypot(y - start_y) > 6.0;
                let _ = start_value;
            }
            (
                EditorDrag::App {
                    start_x,
                    start_y,
                    start_value,
                },
                Some(EditorDoc::DeviceChain(doc)),
            ) => {
                doc.drag_pos = (x, y);
                doc.dragging = (x - start_x).abs() > 10.0;
                if !doc.dragging {
                    // Sin arrastre horizontal: el gesto vertical es el knob.
                    if let Some(idx) = doc.drag_device {
                        let dy = start_y - y;
                        doc.devices[idx].value = (start_value as f32 + dy / 170.0).clamp(0.0, 1.0);
                    }
                }
                let _ = start_x;
            }
            (
                EditorDrag::App {
                    start_y,
                    start_value,
                    ..
                },
                Some(EditorDoc::NumberField(doc)),
            ) => {
                doc.drag(start_value, start_y - y, fine);
            }
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }

    /// Fin de arrastre de aplicación: suelta fantasma y reordena device.
    pub(crate) fn app_pointer_up(&mut self, id: &str) -> Option<Vec<PanelEvent>> {
        let cell = self.rect_of_pub(id)?;
        let comp = self.panel.get_mut(id)?;
        match &mut comp.editor {
            Some(EditorDoc::Browser(doc)) => {
                doc.dragging = false;
                doc.drag_node = None;
            }
            Some(EditorDoc::DeviceChain(doc)) => {
                if doc.dragging {
                    if let Some(from) = doc.drag_device {
                        let rects = device_card_rects(cell, doc);
                        let (x, _) = doc.drag_pos;
                        let to = rects
                            .iter()
                            .rposition(|r| x >= r.x)
                            .unwrap_or(0)
                            .min(doc.devices.len().saturating_sub(1));
                        doc.move_device(from, to);
                    }
                }
                doc.dragging = false;
                doc.drag_device = None;
            }
            Some(EditorDoc::AutomationLane(doc)) => {
                doc.hover = None;
            }
            _ => return None,
        }
        Some(self.editor_event(id, GesturePhase::End))
    }

    /// Hover sin arrastre: tooltip de automation y resaltados.
    pub(crate) fn app_hover(&mut self, x: f32, y: f32) {
        let Some(id) = self.hit(x, y) else {
            return;
        };
        let Some(cell) = self.rect_of_pub(&id) else {
            return;
        };
        if let Some(comp) = self.panel.get_mut(&id) {
            match &mut comp.editor {
                Some(EditorDoc::AutomationLane(doc)) => {
                    let area = automation_area(cell);
                    let hover = if inside(area, x, y) {
                        let (beat, _) = automation_at(area, doc, x, y);
                        Some((beat, doc.value_at(beat)))
                    } else {
                        None
                    };
                    if doc.hover != hover {
                        doc.hover = hover;
                        self.dirty = true;
                    }
                }
                Some(EditorDoc::ContextMenu(doc)) if doc.open => {
                    let list = menu_list_rect(cell, doc.items.len());
                    if inside(list, x, y) {
                        let row = ((y - list.y - 5.0) / MENU_ROW_H).floor() as usize;
                        if doc.highlighted != Some(row) {
                            doc.highlighted = Some(row);
                            self.dirty = true;
                        }
                    }
                }
                Some(EditorDoc::Dropdown(doc)) if doc.open => {
                    let list = dropdown_list_rect(cell, doc.options.len());
                    if inside(list, x, y) {
                        let row = ((y - list.y - 5.0) / MENU_ROW_H).floor() as usize;
                        if doc.highlighted != row && row < doc.options.len() {
                            doc.highlighted = row;
                            self.dirty = true;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Avanza matrices de sesión (parpadeo, progreso, borde de compás).
    pub fn tick_session(&mut self, dt_s: f32, bpm: f32) -> bool {
        let mut moved = false;
        for comp in self.panel.rows.iter_mut().flatten() {
            if let Some(EditorDoc::SessionGrid(doc)) = &mut comp.editor {
                let before = doc.blink_on;
                doc.tick(dt_s, bpm);
                moved |= before != doc.blink_on || dt_s > 0.0;
            }
        }
        if moved {
            self.dirty = true;
        }
        moved
    }
}
