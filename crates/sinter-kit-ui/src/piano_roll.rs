//! Piano roll: documento de notas y edición (añadir/mover/redimensionar/
//! borrar) con snap. Sin renderer: coordenadas en beats y MIDI.

use crate::editors::BeatView;

/// Una nota del piano roll.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub start_beats: f32,
    pub len_beats: f32,
    pub midi: u8,
    /// Velocidad 0..=1; tiñe la nota en el dibujo.
    pub velocity: f32,
}

impl Note {
    #[must_use]
    pub fn end_beats(&self) -> f32 {
        self.start_beats + self.len_beats
    }
    fn contains(&self, beat: f32, midi: u8) -> bool {
        midi == self.midi && beat >= self.start_beats && beat < self.end_beats()
    }
}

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
        };
        self.notes.push(note);
        self.selected = Some(self.notes.len() - 1);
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
    /// Fin del documento en beats.
    #[must_use]
    pub fn len_beats(&self) -> f32 {
        self.notes.iter().map(Note::end_beats).fold(0.0, f32::max)
    }
}
