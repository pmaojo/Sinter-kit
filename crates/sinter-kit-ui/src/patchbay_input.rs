//! Gesto del patchbay dentro del controlador: arrastrar desde un jack crea
//! el cable fantasma y soltar sobre un jack compatible lo enchufa; clic en
//! un cable lo selecciona, arrastrar su clavija lo desenchufa (soltar fuera
//! lo quita) y arrastrar el cuerpo lejos de la curva también lo quita.
//! `pointer_up` no lleva coordenadas en la API del controlador: el fantasma
//! guarda la última posición del puntero y el drop usa esa.

use crate::component::ComponentKind;
use crate::display::{Point, Rect};
use crate::editor_input::EditorDrag;
use crate::editors::EditorDoc;
use crate::gesture::GesturePhase;
use crate::interactive::{PanelController, PanelEvent};
use crate::patchbay::{cable_distance, port_point, PatchBayDoc, PatchGhost};

/// Radio de agarre de un jack y de una clavija, en píxeles de panel.
const PORT_HIT: f32 = 19.0;
/// Distancia máxima a la curva para agarrar el cuerpo del cable.
const CABLE_HIT: f32 = 8.0;
/// Arrastrar el cuerpo más lejos que esto de la curva quita el cable.
const CABLE_YANK: f32 = 72.0;

fn doc_of(comp: &mut crate::component::Component) -> Option<&mut PatchBayDoc> {
    match &mut comp.editor {
        Some(EditorDoc::PatchBay(doc)) => Some(doc),
        _ => None,
    }
}

/// Puerto más cercano al puntero dentro del radio de agarre.
fn port_at(doc: &PatchBayDoc, cell: Rect, x: f32, y: f32) -> Option<String> {
    doc.ports
        .iter()
        .map(|p| {
            let q = port_point(cell, p);
            (((q.x - x).powi(2) + (q.y - y).powi(2)).sqrt(), p.id.clone())
        })
        .filter(|(d, _)| *d <= PORT_HIT)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

/// Cable bajo el puntero y distancia a su curva.
fn cable_at(doc: &PatchBayDoc, cell: Rect, x: f32, y: f32) -> Option<(usize, f32)> {
    doc.cables
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let f = doc.port(&c.from)?;
            let t = doc.port(&c.to)?;
            let d = cable_distance(port_point(cell, f), port_point(cell, t), Point::new(x, y));
            Some((i, d))
        })
        .filter(|(_, d)| *d <= CABLE_HIT)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

impl PanelController {
    fn is_patchbay(&mut self, id: &str) -> bool {
        matches!(
            self.panel.get_mut(id).map(|c| c.kind),
            Some(ComponentKind::PatchBay)
        )
    }

    /// Puntero abajo sobre el patchbay; `None` si el componente no lo es.
    pub(crate) fn patch_pointer_down(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
    ) -> Option<Vec<PanelEvent>> {
        if !self.is_patchbay(id) {
            return None;
        }
        let comp = self.panel.get_mut(id)?;
        let doc = doc_of(comp)?;
        // 1) Clavija en una entrada ocupada: desenchufa ese extremo y el
        //    fantasma nace de la salida; soltar fuera quita el cable. En
        //    una salida, arrastrar siempre crea cable nuevo (reparto).
        for idx in 0..doc.cables.len() {
            let cable = doc.cables[idx].clone();
            for (end, other) in [(&cable.to, &cable.from)] {
                let Some(port) = doc.port(end) else { continue };
                let q = port_point(cell, port);
                if ((q.x - x).powi(2) + (q.y - y).powi(2)).sqrt() <= PORT_HIT {
                    doc.disconnect(idx);
                    doc.ghost = Some(PatchGhost {
                        from: other.clone(),
                        x: (x - cell.x) / cell.w,
                        y: (y - cell.y) / cell.h,
                    });
                    self.editor_drag = Some(EditorDrag::PatchGhost);
                    self.drag_id = Some(id.into());
                    return Some(self.editor_event(id, GesturePhase::Begin));
                }
            }
        }
        // 2) Jack libre u ocupado (reparto): cable nuevo desde ahí.
        if let Some(port) = port_at(doc, cell, x, y) {
            doc.ghost = Some(PatchGhost {
                from: port,
                x: (x - cell.x) / cell.w,
                y: (y - cell.y) / cell.h,
            });
            doc.selected = None;
            self.editor_drag = Some(EditorDrag::PatchGhost);
            self.drag_id = Some(id.into());
            return Some(self.editor_event(id, GesturePhase::Begin));
        }
        // 3) Cuerpo de un cable: selecciona y permite arrancarlo.
        if let Some((idx, _)) = cable_at(doc, cell, x, y) {
            doc.selected = Some(idx);
            self.editor_drag = Some(EditorDrag::PatchCable { idx });
            self.drag_id = Some(id.into());
            return Some(self.editor_event(id, GesturePhase::Begin));
        }
        doc.selected = None;
        Some(self.editor_event(id, GesturePhase::Change))
    }

    /// Arrastre en curso: el fantasma sigue al puntero; el cuerpo del cable
    /// arrastrado lejos de su curva lo quita.
    pub(crate) fn patch_pointer_move(
        &mut self,
        id: &str,
        cell: Rect,
        x: f32,
        y: f32,
    ) -> Option<Vec<PanelEvent>> {
        let drag = self.editor_drag?;
        if !matches!(drag, EditorDrag::PatchGhost | EditorDrag::PatchCable { .. }) {
            return None;
        }
        let comp = self.panel.get_mut(id)?;
        let doc = doc_of(comp)?;
        match drag {
            EditorDrag::PatchGhost => {
                if let Some(ghost) = &mut doc.ghost {
                    ghost.x = (x - cell.x) / cell.w;
                    ghost.y = (y - cell.y) / cell.h;
                }
                doc.hover_port = port_at(doc, cell, x, y)
                    .filter(|p| doc.ghost.as_ref().is_some_and(|g| &g.from != p));
            }
            EditorDrag::PatchCable { idx } => {
                let yanked = doc.cables.get(idx).is_some_and(|c| {
                    let (Some(f), Some(t)) = (doc.port(&c.from), doc.port(&c.to)) else {
                        return false;
                    };
                    cable_distance(port_point(cell, f), port_point(cell, t), Point::new(x, y))
                        > CABLE_YANK
                });
                if yanked {
                    doc.disconnect(idx);
                    self.editor_drag = None;
                }
            }
            _ => unreachable!(),
        }
        Some(self.editor_event(id, GesturePhase::Change))
    }

    /// Soltar: si hay fantasma sobre un jack compatible, enchufa; si no,
    /// el fantasma se desvanece (y el cable desenchufado queda quitado).
    pub(crate) fn patch_pointer_up(&mut self, id: &str) -> Option<Vec<PanelEvent>> {
        if !self.is_patchbay(id) {
            return None;
        }
        let cell = self.rect_of_pub(id)?;
        let comp = self.panel.get_mut(id)?;
        let doc = doc_of(comp)?;
        if let Some(ghost) = doc.ghost.take() {
            let (x, y) = (cell.x + ghost.x * cell.w, cell.y + ghost.y * cell.h);
            if let Some(target) = port_at(doc, cell, x, y) {
                // connect valida dirección/señal/duplicado/ocupado/ciclo;
                // un drop inválido simplemente no enchufa.
                let _ = doc.connect(&ghost.from, &target);
            }
            doc.hover_port = None;
        }
        self.editor_drag = None;
        Some(self.editor_event(id, GesturePhase::End))
    }

    /// Hover sin arrastre: resalta jack o cable (y sus extremos al dibujar).
    pub(crate) fn patch_hover(&mut self, x: f32, y: f32) {
        let Some(id) = self.hit(x, y) else {
            return;
        };
        if !self.is_patchbay(&id) {
            return;
        }
        let Some(cell) = self.rect_of_pub(&id) else {
            return;
        };
        let Some(comp) = self.panel.get_mut(&id) else {
            return;
        };
        let Some(doc) = doc_of(comp) else {
            return;
        };
        let hover_port = port_at(doc, cell, x, y);
        let hover_cable = if hover_port.is_none() {
            cable_at(doc, cell, x, y).map(|(i, _)| i)
        } else {
            None
        };
        if doc.hover_port != hover_port || doc.hover_cable != hover_cable {
            doc.hover_port = hover_port;
            doc.hover_cable = hover_cable;
            self.dirty = true;
        }
    }

    /// Esc durante el arrastre: el fantasma se cancela sin enchufar.
    pub(crate) fn patch_cancel(&mut self, id: &str) {
        if let Some(doc) = self.panel.get_mut(id).and_then(doc_of) {
            doc.ghost = None;
            doc.hover_port = None;
            self.dirty = true;
        }
    }
}
