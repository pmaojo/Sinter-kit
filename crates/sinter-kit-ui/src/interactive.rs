//! Controlador interactivo de panel: traduce puntero/rueda/teclado de
//! cualquier carcasa (winit, React/Tauri) al gesto del núcleo. Una sola
//! implementación; las carcasas solo reenvían eventos y pintan.
use crate::ballistics::VuMeter;
use crate::component::{ComponentKind, Panel};
use crate::display::DisplayList;
use crate::draw_panel::draw_panel;
use crate::gesture::{key, wheel, AdjustKey, DragGesture, GesturePhase};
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
    drag: DragGesture,
    drag_id: Option<String>,
    focus_id: Option<String>,
    last_click: Option<(String, u64)>,
    meters: HashMap<String, (VuMeter, VuMeter)>,
    dirty: bool,
}
impl PanelController {
    #[must_use]
    pub fn new(panel: Panel, theme: Theme) -> Self {
        Self {
            panel,
            theme,
            drag: DragGesture::new(),
            drag_id: None,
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
    fn hit(&self, x: f32, y: f32) -> Option<String> {
        let rects = self.panel.layout();
        self.panel
            .rows
            .iter()
            .flatten()
            .zip(rects.iter())
            .find(|(_, r)| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h)
            .map(|(c, _)| c.id.clone())
    }
    fn set_value(&mut self, id: &str, value: f32, phase: GesturePhase) -> Option<PanelEvent> {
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
    pub fn pointer_down(&mut self, x: f32, y: f32, now_ms: u64) -> Vec<PanelEvent> {
        let Some(id) = self.hit(x, y) else {
            return Vec::new();
        };
        self.focus_id = Some(id.clone());
        let kind = self.panel.get_mut(&id).map(|c| c.kind);
        match kind {
            Some(ComponentKind::Button(_)) | Some(ComponentKind::Rocker(_)) => {
                let current = self.panel.get_mut(&id).map_or(0.0, |c| c.value);
                let next = if current > 0.5 { 0.0 } else { 1.0 };
                return self
                    .set_value(&id, next, GesturePhase::Change)
                    .into_iter()
                    .collect();
            }
            Some(ComponentKind::VuTwin) | None => return Vec::new(),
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
    pub fn pointer_move(&mut self, _x: f32, y: f32, fine: bool) -> Vec<PanelEvent> {
        let (Some(id), Some(value)) = (self.drag_id.clone(), self.drag.drag(y, fine)) else {
            return Vec::new();
        };
        self.set_value(&id, value, GesturePhase::Change)
            .into_iter()
            .collect()
    }
    pub fn pointer_up(&mut self) -> Vec<PanelEvent> {
        let Some(id) = self.drag_id.take() else {
            return Vec::new();
        };
        self.drag.end();
        let value = self.panel.get_mut(&id).map_or(0.5, |c| c.value);
        vec![PanelEvent {
            id,
            value,
            phase: GesturePhase::End,
        }]
    }
    /// Esc durante el drag: restaura el valor de partida.
    pub fn cancel(&mut self) -> Vec<PanelEvent> {
        let Some(id) = self.drag_id.take() else {
            return Vec::new();
        };
        let (_, start) = self.drag.cancel();
        self.set_value(&id, start, GesturePhase::Cancel)
            .into_iter()
            .collect()
    }
    pub fn wheel(&mut self, x: f32, y: f32, notches: f32, fine: bool) -> Vec<PanelEvent> {
        let Some(id) = self.hit(x, y) else {
            return Vec::new();
        };
        self.focus_id = Some(id.clone());
        let kind = self.panel.get_mut(&id).map(|c| c.kind);
        if matches!(
            kind,
            Some(ComponentKind::Button(_))
                | Some(ComponentKind::Rocker(_))
                | Some(ComponentKind::VuTwin)
        ) {
            return Vec::new();
        }
        let current = self.panel.get_mut(&id).map_or(0.5, |c| c.value);
        self.set_value(&id, wheel(current, notches, fine), GesturePhase::Change)
            .into_iter()
            .collect()
    }
    pub fn key(&mut self, key_name: &str, fine: bool) -> Vec<PanelEvent> {
        let Some(id) = self.focus_id.clone() else {
            return Vec::new();
        };
        if key_name == "Escape" {
            return self.cancel();
        }
        // Balancín/botón con foco: Espacio o Enter bascula on/off.
        let kind = self.panel.get_mut(&id).map(|c| c.kind);
        if matches!(
            kind,
            Some(ComponentKind::Rocker(_)) | Some(ComponentKind::Button(_))
        ) && matches!(key_name, " " | "Space" | "Enter")
        {
            let current = self.panel.get_mut(&id).map_or(0.0, |c| c.value);
            let next = if current > 0.5 { 0.0 } else { 1.0 };
            return self
                .set_value(&id, next, GesturePhase::Change)
                .into_iter()
                .collect();
        }
        let adjust = match key_name {
            "ArrowUp" | "ArrowRight" => AdjustKey::Up,
            "ArrowDown" | "ArrowLeft" => AdjustKey::Down,
            "PageUp" => AdjustKey::PageUp,
            "PageDown" => AdjustKey::PageDown,
            "Home" => AdjustKey::Home,
            "End" => AdjustKey::End,
            _ => return Vec::new(),
        };
        let current = self.panel.get_mut(&id).map_or(0.5, |c| c.value);
        match key(current, adjust, fine) {
            Some(value) => self
                .set_value(&id, value, GesturePhase::Change)
                .into_iter()
                .collect(),
            None => Vec::new(),
        }
    }
    /// Valor externo (host/automatización/preset): snap sin rampa.
    pub fn set_external(&mut self, id: &str, value: f32) {
        if self.drag_id.as_deref() == Some(id) {
            return; // el gesto manda hasta End
        }
        let _ = self.set_value(id, value, GesturePhase::Change);
    }
    /// Alimenta todos los VU del panel con RMS lineal L/R y avanza agujas.
    /// Devuelve true si alguna aguja se movió lo bastante para repintar.
    pub fn tick_vu(&mut self, dt: f32, rms_l: f32, rms_r: f32) -> bool {
        let ids: Vec<String> = self
            .panel
            .rows
            .iter()
            .flatten()
            .filter(|c| matches!(c.kind, ComponentKind::VuTwin))
            .map(|c| c.id.clone())
            .collect();
        let mut moved = false;
        for id in ids {
            let (ml, mr) = self
                .meters
                .entry(id.clone())
                .or_insert_with(|| (VuMeter::new(), VuMeter::new()));
            ml.update(dt, rms_l);
            mr.update(dt, rms_r);
            let (l, r) = (
                ml.needle.position.clamp(0.0, 1.0),
                mr.needle.position.clamp(0.0, 1.0),
            );
            if let Some(comp) = self.panel.get_mut(&id) {
                if (comp.value - l).abs() > 0.0005 || (comp.value_r - r).abs() > 0.0005 {
                    comp.value = l;
                    comp.value_r = r;
                    moved = true;
                }
            }
        }
        if moved {
            self.dirty = true;
        }
        moved
    }
}
#[cfg(test)]
#[path = "interactive_tests.rs"]
mod tests;
