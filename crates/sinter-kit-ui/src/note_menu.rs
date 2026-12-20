//! Menús de notas de la workstation: menú de escala (raíz + tipo),
//! menú de edición (split/join/quantize/legato/tiempo/transpose/
//! fit-to-scale/chance/velocity) y búsqueda de notas (note find).
//! Documentos de superficie: las operaciones viven en
//! `sinter-kit-logic::note_ops` como funciones puras; aquí solo se
//! decide qué fila se elige y se aplica al piano roll.

use crate::app_controls::MenuItem;
use crate::editors::note_name;
pub use crate::note_find::{NoteFindDoc, NoteFindMode};
use crate::piano_roll::PianoRollDoc;
use sinter_kit_logic::{NoteEditOp, ScaleKind};

/// Menú de escala: raíz (12) y tipo (catálogo), con marca en activo.
#[derive(Debug, Clone, PartialEq)]
pub struct ScaleMenuDoc {
    pub root: u8,
    pub kind: ScaleKind,
    pub highlighted: usize,
    /// Última escala elegida `(raíz, tipo)`, la consume la app.
    pub chosen: Option<(u8, ScaleKind)>,
}

impl Default for ScaleMenuDoc {
    fn default() -> Self {
        Self {
            root: 0,
            kind: ScaleKind::Major,
            highlighted: 0,
            chosen: None,
        }
    }
}

impl ScaleMenuDoc {
    /// Filas: 12 raíces y luego los tipos del catálogo.
    #[must_use]
    pub fn items(&self) -> Vec<MenuItem> {
        let mut items: Vec<MenuItem> = (0..12)
            .map(|root| MenuItem {
                checked: root == self.root,
                ..MenuItem::new(&format!(
                    "Root {}",
                    note_name(60 + root).trim_end_matches('4')
                ))
            })
            .collect();
        items.push(MenuItem::separator());
        items.extend(ScaleKind::ALL.iter().map(|kind| MenuItem {
            checked: *kind == self.kind,
            ..MenuItem::new(kind.label())
        }));
        items
    }

    /// Elige una fila; devuelve la escala resultante si cambió algo.
    pub fn choose(&mut self, idx: usize) -> Option<(u8, ScaleKind)> {
        self.highlighted = idx;
        if idx < 12 {
            self.root = idx as u8;
        } else {
            self.kind = *ScaleKind::ALL.get(idx - 13)?;
        }
        self.chosen = Some((self.root, self.kind));
        self.chosen
    }

    /// Aplica la escala elegida a un piano roll (sombreado + fit).
    pub fn apply_to(&self, doc: &mut PianoRollDoc) {
        doc.scale = Some((self.root, self.kind));
    }

    pub fn move_highlight(&mut self, delta: i32) {
        let len = self.items().len() as i32;
        let mut next = (self.highlighted as i32 + delta).clamp(0, len - 1);
        if next == 12 {
            next = (next + delta.signum()).clamp(0, len - 1);
        }
        self.highlighted = next as usize;
    }
}

/// Menú de edición de notas con parámetros de superficie (rejilla,
/// playhead, escala activa). Cada fila es una `NoteEditOp`.
#[derive(Debug, Clone, PartialEq)]
pub struct NoteEditMenuDoc {
    pub grid_beats: f32,
    pub playhead_beats: f32,
    pub root: u8,
    pub kind: ScaleKind,
    pub highlighted: usize,
    pub last_op: Option<String>,
}

impl Default for NoteEditMenuDoc {
    fn default() -> Self {
        Self {
            grid_beats: 0.25,
            playhead_beats: 0.0,
            root: 0,
            kind: ScaleKind::Major,
            highlighted: 0,
            last_op: None,
        }
    }
}

impl NoteEditMenuDoc {
    /// Operaciones del menú, en orden de fila.
    #[must_use]
    pub fn ops(&self) -> Vec<NoteEditOp> {
        let g = self.grid_beats;
        vec![
            NoteEditOp::SplitAt(self.playhead_beats),
            NoteEditOp::SplitEvery(g),
            NoteEditOp::Join,
            NoteEditOp::Quantize {
                grid_beats: g,
                strength: 1.0,
            },
            NoteEditOp::Quantize {
                grid_beats: g,
                strength: 0.5,
            },
            NoteEditOp::Legato { gap_beats: 0.02 },
            NoteEditOp::ShiftTime(-g),
            NoteEditOp::ShiftTime(g),
            NoteEditOp::StretchTime {
                factor: 2.0,
                anchor_beats: 0.0,
            },
            NoteEditOp::StretchTime {
                factor: 0.5,
                anchor_beats: 0.0,
            },
            NoteEditOp::Transpose(12),
            NoteEditOp::Transpose(-12),
            NoteEditOp::Transpose(1),
            NoteEditOp::Transpose(-1),
            NoteEditOp::FitToScale(self.kind.scale(self.root)),
            NoteEditOp::SetChance(0.75),
            NoteEditOp::SetChance(0.5),
            NoteEditOp::SetChance(1.0),
            NoteEditOp::ScaleVelocity(1.2),
            NoteEditOp::ScaleVelocity(0.8),
            NoteEditOp::VelocityRamp { from: 0.3, to: 1.0 },
            NoteEditOp::SetVelocity(0.8),
        ]
    }

    #[must_use]
    pub fn items(&self) -> Vec<MenuItem> {
        self.ops()
            .iter()
            .map(|op| MenuItem::new(&op.label()))
            .collect()
    }

    /// Aplica la fila elegida al piano roll (a su selección).
    pub fn choose(&mut self, idx: usize, doc: &mut PianoRollDoc) -> bool {
        let Some(op) = self.ops().get(idx).copied() else {
            return false;
        };
        self.highlighted = idx;
        self.last_op = Some(op.label());
        doc.apply_op(&op);
        true
    }

    pub fn move_highlight(&mut self, delta: i32) {
        let len = self.ops().len() as i32;
        self.highlighted = (self.highlighted as i32 + delta).clamp(0, len - 1) as usize;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus_apply_to_roll() {
        let mut roll = PianoRollDoc::default();
        roll.add_note(0.1, 61, 1.0, 0.8);
        roll.add_note(2.0, 60, 1.0, 0.4);
        let mut scale = ScaleMenuDoc::default();
        assert_eq!(scale.choose(2), Some((2, ScaleKind::Major)));
        scale.apply_to(&mut roll);
        assert_eq!(roll.scale, Some((2, ScaleKind::Major)));
        let mut menu = NoteEditMenuDoc {
            playhead_beats: 0.5,
            root: 2,
            ..Default::default()
        };
        roll.select_many(vec![0, 1]);
        assert!(menu.choose(14, &mut roll), "fit to scale");
        assert!(roll.notes.iter().all(|n| roll.in_scale(n.midi)));
        let mut find = NoteFindDoc {
            mode: NoteFindMode::Soft,
            ..Default::default()
        };
        assert_eq!(find.run(&mut roll), 1);
        assert_eq!(roll.selection.len(), 1);
        assert!(find.step(&mut roll, 1));
    }
}
