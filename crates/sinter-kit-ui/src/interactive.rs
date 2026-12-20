//! Controlador interactivo de panel: traduce puntero/rueda/teclado de
//! cualquier carcasa (winit, React/Tauri) al gesto del núcleo. Una sola
//! implementación; las carcasas solo reenvían eventos y pintan.
use crate::ballistics::VuMeter;
use crate::component::ComponentKind;
use crate::display::DisplayList;
use crate::draw_displays::step_rect;
use crate::draw_keys::piano_note_at;
use crate::draw_pads::xy_rect;
use crate::draw_panel::draw_panel;
use crate::gesture::{DragGesture, GesturePhase};
use crate::panel::Panel;
use crate::theme::Theme;
use std::collections::HashMap;
/// Ventana de doble clic/toque para reset (probada en Guitar Studio).
pub const DOUBLE_CLICK_MS: u64 = 320;
/// Cambio de valor emitido hacia la aplicación/host.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelEvent {
    pub id: String,
    pub value: f32,
    pub phase: GesturePhase,
}
/// Panel vivo: modelo + tema + estado de gesto/foco + agujas VU.
pub struct PanelController {
    pub panel: Panel,
    pub theme: Theme,
    pub(crate) drag: DragGesture,
    pub(crate) drag_id: Option<String>,
    pub(crate) editor_drag: Option<crate::editor_input::EditorDrag>,
    pub(crate) focus_id: Option<String>,
    pub(crate) last_click: Option<(String, u64)>,
    pub(crate) meters: HashMap<String, (VuMeter, VuMeter)>,
    pub(crate) dirty: bool,
}
impl PanelController {
    #[must_use]
    pub fn new(panel: Panel, theme: Theme) -> Self {
        Self {
            panel,
            theme,
            drag: DragGesture::new(),
            drag_id: None,
            editor_drag: None,
            focus_id: None,
            last_click: None,
            meters: HashMap::new(),
            dirty: true,
        }
    }
    /// Display list actual; la carcasa la pasa a su renderer.
    #[must_use]
    pub fn display_list(&self) -> DisplayList {
        draw_panel(&self.panel, &self.theme)
    }
    /// ¿Hay algo nuevo que pintar? Sin cambios, la carcasa no presenta.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.dirty = true;
    }
    pub(crate) fn hit(&self, x: f32, y: f32) -> Option<String> {
        let rects = self.panel.layout();
        self.panel
            .rows
            .iter()
            .flatten()
            .zip(rects.iter())
            .find(|(_, r)| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h)
            .map(|(c, _)| c.id.clone())
    }
    pub(crate) fn rect_of_pub(&self, id: &str) -> Option<crate::display::Rect> {
        let rects = self.panel.layout();
        self.panel
            .rows
            .iter()
            .flatten()
            .zip(rects.iter())
            .find(|(c, _)| c.id == id)
            .map(|(_, r)| *r)
    }
    pub(crate) fn set_value(
        &mut self,
        id: &str,
        value: f32,
        phase: GesturePhase,
    ) -> Option<PanelEvent> {
        let comp = self.panel.get_mut(id)?;
        let value = value.clamp(0.0, 1.0);
        if (comp.value - value).abs() > f32::EPSILON || phase != GesturePhase::Change {
            comp.value = value;
            self.dirty = true;
            return Some(PanelEvent {
                id: id.into(),
                value,
                phase,
            });
        }
        None
    }
    /// Puntero abajo en coordenadas de panel. `now_ms` para doble clic.
    #[rustfmt::skip]
    pub fn pointer_down(&mut self, x: f32, y: f32, now_ms: u64) -> Vec<PanelEvent> {
        let Some(id) = self.hit(x, y) else {
            return Vec::new();
        };
        self.focus_id = Some(id.clone());
        if let Some(cell) = self.rect_of_pub(&id) {
            if let Some(events) = self.editor_pointer_down(&id, cell, x, y, now_ms) {
                return events;
            }
        }
        let kind = self.panel.get_mut(&id).map(|c| c.kind);
        match kind {
            Some(ComponentKind::Button(_) | ComponentKind::Rocker(_)
                | ComponentKind::LedButton(_) | ComponentKind::LatchingButton(_)
                | ComponentKind::PresetButton(_) | ComponentKind::BacklitButton(_) | ComponentKind::BatToggle) => {
                let current = self.panel.get_mut(&id).map_or(0.0, |c| c.value);
                let next = if current > 0.5 { 0.0 } else { 1.0 };
                return self
                    .set_value(&id, next, GesturePhase::Change)
                    .into_iter()
                    .collect();
            }
            Some(ComponentKind::VuTwin | ComponentKind::Led(_) | ComponentKind::Jack
                | ComponentKind::BananaJack(_) | ComponentKind::Lcd
                | ComponentKind::LedDisplay | ComponentKind::MiniLcd | ComponentKind::LedMeter)
            | None => return Vec::new(),
            Some(ComponentKind::RotarySwitch(n) | ComponentKind::ProgramDial(n)) => {
                let steps = f32::from(n.clamp(2, 12) - 1);
                let current = self.panel.get_mut(&id).map_or(0.0, |c| c.value);
                let next = ((current * steps).round() + 1.0) % (steps + 1.0) / steps;
                return self
                    .set_value(&id, next, GesturePhase::Change)
                    .into_iter()
                    .collect();
            }
            Some(ComponentKind::StepRow) => {
                let rect = self.rect_of_pub(&id).unwrap();
                for i in 0..16usize {
                    let r = step_rect(rect, i);
                    if x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h {
                        if let Some(comp) = self.panel.get_mut(&id) {
                            comp.steps ^= 1 << i;
                            comp.value = f32::from(comp.steps.count_ones() as u16) / 16.0;
                            self.dirty = true;
                            let value = comp.value;
                            return vec![PanelEvent {
                                id,
                                value,
                                phase: GesturePhase::Change,
                            }];
                        }
                    }
                }
                return Vec::new();
            }
            Some(ComponentKind::MembraneButton(_)) => {
                // Momentáneo mientras dura el contacto.
                self.drag_id = Some(id.clone());
                return self
                    .set_value(&id, 1.0, GesturePhase::Begin)
                    .into_iter()
                    .collect();
            }
            Some(ComponentKind::Pad(_)) => {
                let rect = self.rect_of_pub(&id).unwrap();
                let velocity = (1.0 - (y - rect.y) / rect.h).clamp(0.25, 1.0);
                self.drag_id = Some(id.clone());
                return self
                    .set_value(&id, velocity, GesturePhase::Begin)
                    .into_iter()
                    .collect();
            }
            Some(ComponentKind::Piano) => {
                let rect = self.rect_of_pub(&id).unwrap();
                let Some(note) = piano_note_at(rect, x, y) else {
                    return Vec::new();
                };
                if let Some(comp) = self.panel.get_mut(&id) {
                    comp.aux = 1.0;
                }
                self.drag_id = Some(id.clone());
                return self
                    .set_value(&id, note as f32 / 23.0, GesturePhase::Begin)
                    .into_iter()
                    .collect();
            }
            Some(ComponentKind::XyPad) => {
                let rect = xy_rect(self.rect_of_pub(&id).unwrap());
                let vx = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
                let vy = (1.0 - (y - rect.y) / rect.h).clamp(0.0, 1.0);
                if let Some(comp) = self.panel.get_mut(&id) {
                    comp.value_r = vy;
                }
                self.drag_id = Some(id.clone());
                self.drag.begin(y, vx);
                return self
                    .set_value(&id, vx, GesturePhase::Begin)
                    .into_iter()
                    .collect();
            }
            _ => {}
        }
        // Doble clic: reset al default, sin empezar drag.
        if let Some((last_id, last_ms)) = &self.last_click {
            if *last_id == id && now_ms.saturating_sub(*last_ms) <= DOUBLE_CLICK_MS {
                self.last_click = None;
                let default = self.panel.get_mut(&id).map_or(0.5, |c| c.default);
                return self
                    .set_value(&id, default, GesturePhase::Change)
                    .into_iter()
                    .collect();
            }
        }
        self.last_click = Some((id.clone(), now_ms));
        let value = self.panel.get_mut(&id).map_or(0.5, |c| c.value);
        self.drag.begin(y, value);
        self.drag_id = Some(id.clone());
        vec![PanelEvent {
            id,
            value,
            phase: GesturePhase::Begin,
        }]
    }
    pub fn pointer_move(&mut self, x: f32, y: f32, fine: bool) -> Vec<PanelEvent> {
        let Some(id) = self.drag_id.clone() else {
            self.patch_hover(x, y);
            self.app_hover(x, y);
            return Vec::new();
        };
        if self.editor_drag.is_some() {
            if let Some(cell) = self.rect_of_pub(&id) {
                if let Some(events) = self.editor_pointer_move(&id, cell, x, y, fine) {
                    return events;
                }
            }
        }
        let kind = self.panel.get_mut(&id).map(|c| c.kind);
        match kind {
            Some(ComponentKind::XyPad) => {
                let rect = xy_rect(self.rect_of_pub(&id).unwrap());
                let vx = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
                let vy = (1.0 - (y - rect.y) / rect.h).clamp(0.0, 1.0);
                if let Some(comp) = self.panel.get_mut(&id) {
                    comp.value_r = vy;
                }
                return self
                    .set_value(&id, vx, GesturePhase::Change)
                    .into_iter()
                    .collect();
            }
            Some(ComponentKind::Piano) => {
                let rect = self.rect_of_pub(&id).unwrap();
                if let Some(note) = piano_note_at(rect, x, y) {
                    return self
                        .set_value(&id, note as f32 / 23.0, GesturePhase::Change)
                        .into_iter()
                        .collect();
                }
                return Vec::new();
            }
            Some(ComponentKind::Pad(_) | ComponentKind::MembraneButton(_)) => return Vec::new(),
            _ => {}
        }
        let Some(value) = self.drag.drag(y, fine) else {
            return Vec::new();
        };
        self.set_value(&id, value, GesturePhase::Change)
            .into_iter()
            .collect()
    }
    /// Esc durante el drag: restaura el valor de partida.
    pub fn cancel(&mut self) -> Vec<PanelEvent> {
        let Some(id) = self.drag_id.take() else {
            return Vec::new();
        };
        self.editor_drag = None;
        self.patch_cancel(&id);
        let (_, start) = self.drag.cancel();
        self.set_value(&id, start, GesturePhase::Cancel)
            .into_iter()
            .collect()
    }
}
#[cfg(test)]
#[path = "interactive_tests.rs"]
mod tests;
