//! Gesto de la capa aplicación: sesión, automation, browser, presets,
//! menú, diálogo, dropdown, número y device chain en el controlador.

use crate::component::ComponentKind;
use crate::display::Rect;
use crate::draw_app_automation::{automation_area, automation_at, curve_handle};
use crate::draw_app_browser::{
    browser_list_area, browser_search_rect, list_row_rect, preset_category_rects, preset_list_area,
    preset_step_rects, ROW_H,
};
use crate::draw_app_controls::{
    dropdown_field_rect, dropdown_list_rect, menu_list_rect, menu_trigger_rect, MENU_ROW_H,
};
use crate::draw_app_device::{device_bypass_rect, device_card_rects, device_collapse_rect};
use crate::draw_app_dialog::{dialog_button_rects, dialog_reopen_rect};
use crate::draw_app_number::number_field_rect;
use crate::draw_app_session::{session_zones, SessionZone};
use crate::editor_input::EditorDrag;
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};

fn inside(r: Rect, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

impl PanelController {
    fn app_begin(&mut self, id: &str, drag: EditorDrag) -> Vec<PanelEvent> {
        self.editor_drag = Some(drag);
        self.drag_id = Some(id.into());
        self.editor_event(id, GesturePhase::Begin)
    }

    /// Puntero abajo sobre un componente de aplicación.
    pub(crate) fn app_pointer_down(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        now_ms: u64,
    ) -> Option<Vec<PanelEvent>> {
        let comp = self.panel.get_mut(id)?;
        match (&comp.kind, &mut comp.editor) {
            (ComponentKind::SessionGrid, Some(EditorDoc::SessionGrid(doc))) => {
                let hit = session_zones(cell, doc.tracks.len(), doc.scenes.len())
                    .into_iter()
                    .find(|(_, r)| inside(*r, x, y));
                let Some((zone, _)) = hit else {
                    return Some(Vec::new());
                };
                match zone {
                    SessionZone::Clip(t, s) => {
                        doc.launch_clip(t, s);
                    }
                    SessionZone::Scene(s) => {
                        doc.launch_scene(s);
                    }
                    SessionZone::Mute(t) => {
                        doc.toggle_mute(t);
                    }
                    SessionZone::Solo(t) => {
                        doc.toggle_solo(t);
                    }
                    SessionZone::Arm(t) => {
                        doc.toggle_arm(t);
                    }
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            (ComponentKind::AutomationLane, Some(EditorDoc::AutomationLane(doc))) => {
                let area = automation_area(cell);
                if !inside(area, x, y) {
                    return Some(Vec::new());
                }
                let (beat, value) = automation_at(area, doc, x, y);
                doc.hover = Some((beat, doc.value_at(beat)));
                // Tirador de curva primero: rombo en el punto medio.
                for i in 0..doc.points.len().saturating_sub(1) {
                    if let Some(p) = curve_handle(area, doc, i) {
                        if (x - p.x).hypot(y - p.y) <= 11.0 {
                            doc.selected = Some(i);
                            return Some(self.app_begin(id, EditorDrag::AppCurve(i)));
                        }
                    }
                }
                let beat_tol = doc.len_beats * 14.0 / area.w;
                let idx = match doc.point_near(beat, value, beat_tol, 0.09) {
                    Some(idx) => {
                        doc.selected = Some(idx);
                        idx
                    }
                    None => doc.add_point(beat, value),
                };
                Some(self.app_begin(id, EditorDrag::AppPoint(idx)))
            }
            (ComponentKind::Browser, Some(EditorDoc::Browser(doc))) => {
                if inside(browser_search_rect(cell), x, y) {
                    return Some(self.editor_event(id, GesturePhase::Change));
                }
                let area = browser_list_area(cell);
                if !inside(area, x, y) {
                    return Some(Vec::new());
                }
                let row = ((y - area.y) / ROW_H).floor() as usize;
                let vis = doc.visible_indices();
                let Some(&idx) = vis.get(doc.scroll + row) else {
                    return Some(Vec::new());
                };
                doc.select(idx);
                let node = &doc.nodes[idx];
                let glyph_x = area.x + 12.0 + f32::from(node.depth) * 20.0;
                if node.is_folder() && x <= glyph_x + 18.0 {
                    doc.toggle(idx);
                    return Some(self.editor_event(id, GesturePhase::Change));
                }
                doc.drag_node = Some(idx);
                doc.drag_pos = (x, y);
                doc.dragging = false;
                Some(self.app_begin(
                    id,
                    EditorDrag::App {
                        start_x: x,
                        start_y: y,
                        start_value: 0.0,
                    },
                ))
            }
            (ComponentKind::PresetList, Some(EditorDoc::PresetList(doc))) => {
                for (cat, rect) in preset_category_rects(cell, doc) {
                    if inside(rect, x, y) {
                        doc.set_category(cat);
                        return Some(self.editor_event(id, GesturePhase::Change));
                    }
                }
                let (prev, next) = preset_step_rects(cell);
                if inside(prev, x, y) {
                    doc.step(-1);
                    return Some(self.editor_event(id, GesturePhase::Change));
                }
                if inside(next, x, y) {
                    doc.step(1);
                    return Some(self.editor_event(id, GesturePhase::Change));
                }
                let area = preset_list_area(cell);
                if !inside(area, x, y) {
                    return Some(Vec::new());
                }
                let row = ((y - area.y) / ROW_H).floor() as usize;
                let vis = doc.visible_indices();
                let Some(&idx) = vis.get(doc.scroll + row) else {
                    return Some(Vec::new());
                };
                let rect = list_row_rect(area, row);
                doc.selected = Some(idx);
                if x >= rect.x + rect.w - 38.0 {
                    doc.toggle_favorite(idx);
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            (ComponentKind::ContextMenu, Some(EditorDoc::ContextMenu(doc))) => {
                if inside(menu_trigger_rect(cell), x, y) {
                    doc.open = !doc.open;
                    return Some(self.editor_event(id, GesturePhase::Change));
                }
                if doc.open {
                    let list = menu_list_rect(cell, doc.items.len());
                    if inside(list, x, y) {
                        let row = ((y - list.y - 5.0) / MENU_ROW_H).floor() as usize;
                        doc.highlighted = Some(row);
                        doc.choose(row);
                        return Some(self.editor_event(id, GesturePhase::Change));
                    }
                    doc.open = false;
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            (ComponentKind::ModalDialog, Some(EditorDoc::ModalDialog(doc))) => {
                if !doc.open {
                    if inside(dialog_reopen_rect(cell), x, y) {
                        doc.reopen();
                    }
                    return Some(self.editor_event(id, GesturePhase::Change));
                }
                for (i, rect) in dialog_button_rects(cell, doc.buttons.len())
                    .into_iter()
                    .enumerate()
                {
                    if inside(rect, x, y) {
                        doc.focused = i;
                        doc.press_button(i);
                        break;
                    }
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            (ComponentKind::Dropdown, Some(EditorDoc::Dropdown(doc))) => {
                if inside(dropdown_field_rect(cell), x, y) {
                    doc.toggle_open();
                    return Some(self.editor_event(id, GesturePhase::Change));
                }
                if doc.open {
                    let list = dropdown_list_rect(cell, doc.options.len());
                    if inside(list, x, y) {
                        let row = ((y - list.y - 5.0) / MENU_ROW_H).floor() as usize;
                        doc.choose(row);
                    } else {
                        doc.open = false;
                    }
                }
                Some(self.editor_event(id, GesturePhase::Change))
            }
            (ComponentKind::NumberField, Some(EditorDoc::NumberField(doc))) => {
                if !inside(number_field_rect(cell), x, y) {
                    return Some(Vec::new());
                }
                // Doble clic: teclear; clic simple: arrastrar.
                let double = self.last_click.as_ref().is_some_and(|(last, ms)| {
                    last == id && now_ms.saturating_sub(*ms) <= crate::interactive::DOUBLE_CLICK_MS
                });
                if double {
                    doc.begin_edit();
                    self.last_click = None;
                    return Some(self.editor_event(id, GesturePhase::Change));
                }
                self.last_click = Some((id.into(), now_ms));
                let start = doc.value;
                Some(self.app_begin(
                    id,
                    EditorDrag::App {
                        start_x: x,
                        start_y: y,
                        start_value: start,
                    },
                ))
            }
            (ComponentKind::DeviceChain, Some(EditorDoc::DeviceChain(doc))) => {
                let rects = device_card_rects(cell, doc);
                for (i, card) in rects.into_iter().enumerate() {
                    if !inside(card, x, y) {
                        continue;
                    }
                    doc.selected = Some(i);
                    if inside(device_bypass_rect(card), x, y) {
                        doc.toggle_bypass(i);
                        return Some(self.editor_event(id, GesturePhase::Change));
                    }
                    if !doc.devices[i].collapsed && inside(device_collapse_rect(card), x, y) {
                        doc.toggle_collapsed(i);
                        return Some(self.editor_event(id, GesturePhase::Change));
                    }
                    if doc.devices[i].collapsed {
                        doc.toggle_collapsed(i);
                        return Some(self.editor_event(id, GesturePhase::Change));
                    }
                    doc.drag_device = Some(i);
                    doc.drag_pos = (x, y);
                    doc.dragging = false;
                    let start = f64::from(doc.devices[i].value);
                    return Some(self.app_begin(
                        id,
                        EditorDrag::App {
                            start_x: x,
                            start_y: y,
                            start_value: start,
                        },
                    ));
                }
                Some(Vec::new())
            }
            _ => None,
        }
    }
}
