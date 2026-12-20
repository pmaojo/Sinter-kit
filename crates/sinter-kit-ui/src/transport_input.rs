//! Gesto de la barra de transporte dentro del controlador: botones,
//! nudge y tap al clic, campo BPM por arrastre vertical (Shift fino),
//! segmentado excluyente, metrónomo, rueda sobre BPM y teclado con foco
//! (Espacio play/stop, flechas BPM). El estado vive en el documento;
//! aquí solo se traduce puntero/rueda/tecla a sus métodos.

use crate::component::ComponentKind;
use crate::display::Rect;
use crate::draw_transport::transport_zones;
use crate::editor_input::EditorDrag;
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};
use crate::transport_bar::TransportControl;

impl PanelController {
    fn transport_doc(&mut self, id: &str) -> Option<&mut crate::transport_bar::TransportBarDoc> {
        match self.panel.get_mut(id).map(|c| &mut c.editor) {
            Some(Some(EditorDoc::Transport(doc))) => Some(doc),
            _ => None,
        }
    }

    /// Puntero abajo sobre la barra; `None` si no es transporte.
    pub(crate) fn transport_pointer_down(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        now_ms: u64,
    ) -> Option<Vec<PanelEvent>> {
        if !matches!(
            self.panel.get_mut(id).map(|c| c.kind),
            Some(ComponentKind::TransportBar)
        ) {
            return None;
        }
        let hit = transport_zones(cell)
            .into_iter()
            .find(|(_, z)| x >= z.x && x <= z.x + z.w && y >= z.y && y <= z.y + z.h);
        let Some((control, _)) = hit else {
            return Some(Vec::new());
        };
        if control == TransportControl::Bpm {
            let start_bpm = self.transport_doc(id)?.bpm();
            self.editor_drag = Some(EditorDrag::TransportBpm {
                start_y: y,
                start_bpm,
            });
            self.drag_id = Some(id.into());
            return Some(self.editor_event(id, GesturePhase::Begin));
        }
        let doc = self.transport_doc(id)?;
        if doc.press(control, now_ms as f64 / 1000.0) {
            Some(self.editor_event(id, GesturePhase::Change))
        } else {
            Some(Vec::new())
        }
    }

    /// Arrastre del campo BPM en curso.
    pub(crate) fn transport_pointer_move(
        &mut self,
        id: &str,
        y: f32,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        let Some(EditorDrag::TransportBpm { start_y, start_bpm }) = self.editor_drag else {
            return None;
        };
        self.transport_doc(id)?
            .drag_bpm(start_bpm, start_y - y, fine);
        Some(self.editor_event(id, GesturePhase::Change))
    }

    /// Rueda sobre la barra: solo el campo BPM responde (±1, fino ±0,1).
    pub(crate) fn transport_wheel(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
        notches: f32,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        if !matches!(
            self.panel.get_mut(id).map(|c| c.kind),
            Some(ComponentKind::TransportBar)
        ) {
            return None;
        }
        let over_bpm = transport_zones(cell).into_iter().any(|(control, z)| {
            control == TransportControl::Bpm
                && x >= z.x
                && x <= z.x + z.w
                && y >= z.y
                && y <= z.y + z.h
        });
        if over_bpm && notches != 0.0 {
            let step = if fine { 0.1 } else { 1.0 };
            self.transport_doc(id)?
                .nudge_bpm(f64::from(notches.signum()) * step);
            return Some(self.editor_event(id, GesturePhase::Change));
        }
        Some(Vec::new())
    }

    /// Teclado con la barra enfocada; `None` si la tecla no es suya.
    pub(crate) fn transport_key(
        &mut self,
        id: &str,
        key_name: &str,
        fine: bool,
    ) -> Option<Vec<PanelEvent>> {
        if !matches!(
            self.panel.get_mut(id).map(|c| c.kind),
            Some(ComponentKind::TransportBar)
        ) {
            return None;
        }
        let doc = self.transport_doc(id)?;
        let step = if fine { 0.1 } else { 1.0 };
        match key_name {
            " " | "Space" | "Enter" => {
                if doc.transport.is_moving() {
                    doc.press_stop();
                } else {
                    doc.press_play();
                }
            }
            "ArrowUp" => doc.nudge_bpm(step),
            "ArrowDown" => doc.nudge_bpm(-step),
            "ArrowRight" => doc.seek_bars(1),
            "ArrowLeft" => doc.seek_bars(-1),
            "Home" => doc.seek_start(),
            "l" | "L" => doc.toggle_loop(),
            "p" | "P" => doc.toggle_punch(),
            "c" | "C" => doc.cycle_count_in(),
            _ => return Some(Vec::new()),
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }

    /// Avanza todas las barras del panel (posición y parpadeo de armado)
    /// con el dt de la carcasa; `true` si hay que repintar.
    pub fn tick_transport(&mut self, dt_s: f64) -> bool {
        let mut moved = false;
        for comp in self.panel.rows.iter_mut().flatten() {
            if let Some(EditorDoc::Transport(doc)) = &mut comp.editor {
                let before = (doc.transport.position_beats(), doc.blink_on, doc.state());
                doc.tick(dt_s);
                let after = (doc.transport.position_beats(), doc.blink_on, doc.state());
                moved |= before != after;
            }
        }
        if moved {
            self.dirty = true;
        }
        moved
    }
}
