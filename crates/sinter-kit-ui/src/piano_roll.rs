//! Piano roll: documento de notas y edición (añadir/mover/redimensionar/
//! borrar) con snap. Sin renderer: coordenadas en beats y MIDI.

use crate::editors::BeatView;
use sinter_kit_logic::{NoteEditOp, Scale, ScaleKind};

/// Una nota: el tipo vive en la capa de lógica (`sinter-kit-logic`),
/// fuente de verdad del documento; aquí se re-exporta para el editor.
pub use sinter_kit_logic::Note;

/// Documento del piano roll.
#[derive(Debug, Clone, PartialEq)]
pub struct PianoRollDoc {
    pub notes: Vec<Note>,
    /// Rango de alturas visible, inclusive.
    pub low_midi: u8,
    pub high_midi: u8,
    pub view: BeatView,
    pub playhead_beats: f32,
    pub selected: Option<usize>,
    /// Selección múltiple (note find / menú de edición); `selected`
    /// es el ancla. Vacía = el menú actúa sobre todas.
    pub selection: Vec<usize>,
    /// Escala activa del menú de escala: (raíz 0..=11, tipo).
    pub scale: Option<(u8, ScaleKind)>,
    /// Lane de velocidad bajo la rejilla.
    pub velocity_lane: bool,
}

impl Default for PianoRollDoc {
    fn default() -> Self {
        Self {
            notes: Vec::new(),
            low_midi: 48,
            high_midi: 72,
            view: BeatView::default(),
            playhead_beats: 0.0,
            selected: None,
            selection: Vec::new(),
            scale: None,
            velocity_lane: true,
        }
    }
}

impl PianoRollDoc {
    #[must_use]
    pub fn new(low_midi: u8, high_midi: u8) -> Self {
        Self {
            low_midi: low_midi.min(high_midi),
            high_midi: high_midi.max(low_midi),
            ..Self::default()
        }
    }
    /// Añade nota con snap de inicio y longitud mínima de rejilla.
    /// Devuelve el índice de la nota creada (queda seleccionada).
    pub fn add_note(&mut self, beat: f32, midi: u8, len_beats: f32, velocity: f32) -> usize {
        let note = Note {
            start_beats: self.view.snap(beat),
            len_beats: self.view.snap(len_beats).max(self.view.snap_beats),
            midi: midi.clamp(self.low_midi, self.high_midi),
            velocity: velocity.clamp(0.05, 1.0),
            chance: 1.0,
        };
        self.notes.push(note);
        self.selected = Some(self.notes.len() - 1);
        self.selection = vec![self.notes.len() - 1];
        self.notes.len() - 1
    }
    /// Índice de la nota bajo un punto (la última dibujada manda).
    #[must_use]
    pub fn note_at(&self, beat: f32, midi: u8) -> Option<usize> {
        self.notes.iter().rposition(|n| n.contains(beat, midi))
    }
    /// Mueve una nota con snap; la altura queda dentro del rango visible.
    pub fn move_note(&mut self, idx: usize, beat: f32, midi: u8) {
        let (snap, lo, hi) = (self.view, self.low_midi, self.high_midi);
        if let Some(note) = self.notes.get_mut(idx) {
            note.start_beats = snap.snap(beat);
            note.midi = midi.clamp(lo, hi);
            self.selected = Some(idx);
        }
    }
    /// Redimensiona por el borde derecho con snap y longitud mínima.
    pub fn resize_note(&mut self, idx: usize, end_beat: f32) {
        let view = self.view;
        if let Some(note) = self.notes.get_mut(idx) {
            let end = view.snap(end_beat).max(note.start_beats + view.snap_beats);
            note.len_beats = end - note.start_beats;
            self.selected = Some(idx);
        }
    }
    /// Borra una nota; limpia la selección si apuntaba a ella o más allá.
    pub fn delete_note(&mut self, idx: usize) -> bool {
        if idx >= self.notes.len() {
            return false;
        }
        self.notes.remove(idx);
        self.selection.retain(|&i| i != idx);
        for i in &mut self.selection {
            if *i > idx {
                *i -= 1;
            }
        }
        self.selected = match self.selected {
            Some(sel) if sel == idx => None,
            Some(sel) if sel > idx => Some(sel - 1),
            other => other,
        };
        true
    }
    /// Notas que suenan en un beat (para el host/preview).
    #[must_use]
    pub fn notes_at_beat(&self, beat: f32) -> Vec<Note> {
        self.notes
            .iter()
            .copied()
            .filter(|n| beat >= n.start_beats && beat < n.end_beats())
            .collect()
    }
    /// Selecciona una nota (ancla + selección unitaria).
    pub fn select(&mut self, idx: usize) {
        if idx < self.notes.len() {
            self.selected = Some(idx);
            self.selection = vec![idx];
        }
    }
    /// Selecciona varias (resultado de note find).
    pub fn select_many(&mut self, indices: Vec<usize>) {
        self.selection = indices
            .into_iter()
            .filter(|&i| i < self.notes.len())
            .collect();
        self.selected = self.selection.first().copied();
    }
    /// Selección sobre la que actúa el menú: la múltiple, o la del
    /// ancla, o vacía (= todas, convención de `note_ops`).
    #[must_use]
    pub fn effective_selection(&self) -> Vec<usize> {
        if !self.selection.is_empty() {
            self.selection.clone()
        } else {
            self.selected.into_iter().collect()
        }
    }
    /// Aplica una operación del menú de edición a la selección.
    pub fn apply_op(&mut self, op: &NoteEditOp) {
        let sel = self.effective_selection();
        self.notes = op.apply(&self.notes, &sel);
        self.selection.clear();
        self.selected = None;
    }
    /// Escala activa como modelo de lógica.
    #[must_use]
    pub fn active_scale(&self) -> Option<Scale> {
        self.scale.map(|(root, kind)| kind.scale(root))
    }
    /// ¿Está la altura en la escala activa? Sin escala, todo vale.
    #[must_use]
    pub fn in_scale(&self, midi: u8) -> bool {
        self.active_scale().is_none_or(|s| s.contains(midi))
    }
    /// Fija velocidad desde el lane (0,05..=1, nunca silencio total).
    pub fn set_velocity(&mut self, idx: usize, velocity: f32) -> bool {
        match self.notes.get_mut(idx) {
            Some(note) => {
                note.velocity = velocity.clamp(0.05, 1.0);
                self.select(idx);
                true
            }
            None => false,
        }
    }
    /// Nota cuyo tallo del lane cae más cerca de un beat (para pintar
    /// velocidad arrastrando por el lane).
    #[must_use]
    pub fn velocity_note_at(&self, beat: f32) -> Option<usize> {
        self.notes
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                (a.start_beats - beat)
                    .abs()
                    .total_cmp(&(b.start_beats - beat).abs())
            })
            .filter(|(_, n)| (n.start_beats - beat).abs() <= self.view.snap_beats.max(0.25))
            .map(|(i, _)| i)
    }
    /// Fin del documento en beats.
    #[must_use]
    pub fn len_beats(&self) -> f32 {
        self.notes.iter().map(Note::end_beats).fold(0.0, f32::max)
    }
}
