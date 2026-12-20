//! Rueda, teclado y alimentación de medidores del controlador.

use crate::ballistics::VuMeter;
use crate::component::ComponentKind;
use crate::gesture::{key, wheel, AdjustKey, GesturePhase};
use crate::interactive::{PanelController, PanelEvent};

impl PanelController {
    pub fn pointer_up(&mut self) -> Vec<PanelEvent> {
        let Some(id) = self.drag_id.take() else {
            return Vec::new();
        };
        if matches!(
            self.editor_drag,
            Some(
                crate::editor_input::EditorDrag::PatchGhost
                    | crate::editor_input::EditorDrag::PatchCable { .. }
            )
        ) {
            self.drag.end();
            if let Some(events) = self.patch_pointer_up(&id) {
                return events;
            }
        }
        if self.editor_drag.is_some() {
            if let Some(events) = self.field_pointer_up(&id) {
                self.editor_drag = None;
                self.drag.end();
                return events;
            }
            if let Some(events) = self.app_pointer_up(&id) {
                self.editor_drag = None;
                self.drag.end();
                return events;
            }
        }
        self.workstation_pointer_up(&id);
        if self.editor_drag.take().is_some() {
            self.dirty = true;
            let value = self.panel.get_mut(&id).map_or(0.5, |c| c.value);
            return vec![PanelEvent {
                id,
                value,
                phase: GesturePhase::End,
            }];
        }
        self.drag.end();
        let kind = self.panel.get_mut(&id).map(|c| c.kind);
        match kind {
            // Pad y piano sueltan; pitch bend vuelve a centro con muelle.
            Some(ComponentKind::Pad(_) | ComponentKind::MembraneButton(_)) => {
                return self
                    .set_value(&id, 0.0, GesturePhase::End)
                    .into_iter()
                    .collect();
            }
            Some(ComponentKind::Piano) => {
                if let Some(comp) = self.panel.get_mut(&id) {
                    comp.aux = 0.0;
                    self.dirty = true;
                }
            }
            Some(ComponentKind::PitchBend) => {
                return self
                    .set_value(&id, 0.5, GesturePhase::End)
                    .into_iter()
                    .collect();
            }
            _ => {}
        }
        let value = self.panel.get_mut(&id).map_or(0.5, |c| c.value);
        vec![PanelEvent {
            id,
            value,
            phase: GesturePhase::End,
        }]
    }
    pub fn wheel(&mut self, x: f32, y: f32, notches: f32, fine: bool) -> Vec<PanelEvent> {
        let Some(id) = self.hit(x, y) else {
            return Vec::new();
        };
        self.focus_id = Some(id.clone());
        if let Some(cell) = self.rect_of_pub(&id) {
            if let Some(events) = self.editor_wheel(&id, cell, x, y, notches, fine) {
                return events;
            }
        }
        let kind = self.panel.get_mut(&id).map(|c| c.kind);
        if matches!(
            kind,
            Some(
                ComponentKind::Button(_)
                    | ComponentKind::Rocker(_)
                    | ComponentKind::LedButton(_)
                    | ComponentKind::MembraneButton(_)
                    | ComponentKind::LatchingButton(_)
                    | ComponentKind::PresetButton(_)
                    | ComponentKind::BacklitButton(_)
                    | ComponentKind::BatToggle
                    | ComponentKind::VuTwin
                    | ComponentKind::Led(_)
                    | ComponentKind::Jack
                    | ComponentKind::BananaJack(_)
                    | ComponentKind::Lcd
                    | ComponentKind::LedDisplay
                    | ComponentKind::MiniLcd
                    | ComponentKind::LedMeter
                    | ComponentKind::Pad(_)
                    | ComponentKind::StepRow
                    | ComponentKind::Piano
                    | ComponentKind::PatchBay
                    | ComponentKind::SessionGrid
                    | ComponentKind::AutomationLane
                    | ComponentKind::ModalDialog
                    | ComponentKind::DeviceChain
            )
        ) {
            return Vec::new();
        }
        if let Some(ComponentKind::RotarySwitch(n) | ComponentKind::ProgramDial(n)) = kind {
            let steps = f32::from(n.clamp(2, 12) - 1);
            let current = self.panel.get_mut(&id).map_or(0.0, |c| c.value);
            let next = ((current * steps).round() + notches.signum()).clamp(0.0, steps) / steps;
            return self
                .set_value(&id, next, GesturePhase::Change)
                .into_iter()
                .collect();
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
        if let Some(events) = self.workstation_key(&id, key_name, fine) {
            return events;
        }
        if let Some(events) = self.app_key(&id, key_name, fine) {
            return events;
        }
        if let Some(events) = self.field_key(&id, key_name, fine) {
            return events;
        }
        if key_name == "Escape" {
            return self.cancel();
        }
        if matches!(key_name, "Delete" | "Backspace") {
            let deleted = match self.panel.get_mut(&id).and_then(|c| c.editor.as_mut()) {
                Some(crate::editors::EditorDoc::PianoRoll(doc)) => {
                    doc.selected.is_some_and(|idx| doc.delete_note(idx))
                }
                Some(crate::editors::EditorDoc::Timeline(doc)) => {
                    doc.selected.is_some_and(|(t, c)| doc.delete_clip(t, c))
                }
                Some(crate::editors::EditorDoc::PatchBay(doc)) => doc.remove_selected(),
                _ => false,
            };
            if deleted {
                self.dirty = true;
                let value = self.panel.get_mut(&id).map_or(0.5, |c| c.value);
                return vec![PanelEvent {
                    id,
                    value,
                    phase: GesturePhase::Change,
                }];
            }
            return Vec::new();
        }
        if let Some(events) = self.transport_key(&id, key_name, fine) {
            return events;
        }
        // Balancín/botón con foco: Espacio o Enter bascula on/off.
        let kind = self.panel.get_mut(&id).map(|c| c.kind);
        if matches!(
            kind,
            Some(
                ComponentKind::Rocker(_)
                    | ComponentKind::Button(_)
                    | ComponentKind::LedButton(_)
                    | ComponentKind::MembraneButton(_)
                    | ComponentKind::LatchingButton(_)
                    | ComponentKind::PresetButton(_)
                    | ComponentKind::BacklitButton(_)
                    | ComponentKind::BatToggle
            )
        ) && matches!(key_name, " " | "Space" | "Enter")
        {
            let current = self.panel.get_mut(&id).map_or(0.0, |c| c.value);
            let next = if current > 0.5 { 0.0 } else { 1.0 };
            return self
                .set_value(&id, next, GesturePhase::Change)
                .into_iter()
                .collect();
        }
        // Rotativo/dial de programa: flechas saltan de categoría en categoría.
        if let Some(ComponentKind::RotarySwitch(n) | ComponentKind::ProgramDial(n)) = kind {
            let dir = match key_name {
                "ArrowUp" | "ArrowRight" => 1.0,
                "ArrowDown" | "ArrowLeft" => -1.0,
                _ => 0.0,
            };
            if dir != 0.0 {
                let steps = f32::from(n.clamp(2, 12) - 1);
                let current = self.panel.get_mut(&id).map_or(0.0, |c| c.value);
                let next = ((current * steps).round() + dir).clamp(0.0, steps) / steps;
                return self
                    .set_value(&id, next, GesturePhase::Change)
                    .into_iter()
                    .collect();
            }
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
    /// Feedback del instrumento (playhead, LED resincronizados):
    /// valor + aux sin emitir evento; el gesto en curso manda en
    /// el valor, el aux (playhead) se actualiza siempre.
    pub fn set_feedback(&mut self, id: &str, value: f32, aux: f32) {
        let dragging = self.drag_id.as_deref() == Some(id);
        if let Some(comp) = self.panel.get_mut(id) {
            let value = value.clamp(0.0, 1.0);
            let aux = aux.clamp(0.0, 1.0);
            if (!dragging && (comp.value - value).abs() > 0.0005) || (comp.aux - aux).abs() > 0.0005
            {
                if !dragging {
                    comp.value = value;
                }
                comp.aux = aux;
                self.dirty = true;
            }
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
