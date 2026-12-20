//! Búsqueda de notas (note find) y la operación de menú de edición
//! con parámetros, sobre las funciones puras de `note_ops`.

use crate::document::Note;
use crate::note_ops;
use crate::sequencer::Scale;

/// Consulta de búsqueda de notas (note find); `None` = sin filtro.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoteQuery {
    pub midi: Option<u8>,
    pub midi_range: Option<(u8, u8)>,
    pub velocity_range: Option<(f32, f32)>,
    /// Solo notas con chance menor que esto (las probabilísticas).
    pub chance_below: Option<f32>,
    /// Solo notas fuera de esta escala.
    pub out_of_scale: Option<Scale>,
    /// Solo notas que solapan el rango de beats.
    pub beats_range: Option<(f32, f32)>,
}

/// Índices que cumplen la consulta, en orden de la lista.
#[must_use]
pub fn find_notes(notes: &[Note], query: &NoteQuery) -> Vec<usize> {
    notes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            query.midi.is_none_or(|m| n.midi == m)
                && query
                    .midi_range
                    .is_none_or(|(lo, hi)| n.midi >= lo && n.midi <= hi)
                && query
                    .velocity_range
                    .is_none_or(|(lo, hi)| n.velocity >= lo && n.velocity <= hi)
                && query.chance_below.is_none_or(|c| n.chance < c)
                && query.out_of_scale.is_none_or(|s| !s.contains(n.midi))
                && query
                    .beats_range
                    .is_none_or(|(a, b)| n.start_beats < b && n.end_beats() > a)
        })
        .map(|(i, _)| i)
        .collect()
}

/// Operación del menú de edición, con sus parámetros ya decididos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoteEditOp {
    SplitAt(f32),
    SplitEvery(f32),
    Join,
    Quantize { grid_beats: f32, strength: f32 },
    Legato { gap_beats: f32 },
    ShiftTime(f32),
    StretchTime { factor: f32, anchor_beats: f32 },
    Transpose(i32),
    FitToScale(Scale),
    SetChance(f32),
    SetVelocity(f32),
    ScaleVelocity(f32),
    VelocityRamp { from: f32, to: f32 },
}

impl NoteEditOp {
    /// Etiqueta de menú.
    #[must_use]
    pub fn label(&self) -> String {
        match *self {
            Self::SplitAt(at) => format!("Split at {at:.2}"),
            Self::SplitEvery(g) => format!("Split every {g:.2}"),
            Self::Join => "Join".into(),
            Self::Quantize { grid_beats, .. } => format!("Quantize {grid_beats:.2}"),
            Self::Legato { .. } => "Legato".into(),
            Self::ShiftTime(d) => format!("Nudge {d:+.2}"),
            Self::StretchTime { factor, .. } => format!("Stretch ×{factor:.2}"),
            Self::Transpose(s) => format!("Transpose {s:+} st"),
            Self::FitToScale(_) => "Fit to scale".into(),
            Self::SetChance(c) => format!("Chance {:.0}%", c * 100.0),
            Self::SetVelocity(v) => format!("Velocity {:.0}", v * 127.0),
            Self::ScaleVelocity(f) => format!("Velocity ×{f:.2}"),
            Self::VelocityRamp { .. } => "Velocity ramp".into(),
        }
    }

    /// Aplica la operación a la selección (vacía = todas).
    #[must_use]
    pub fn apply(&self, notes: &[Note], selection: &[usize]) -> Vec<Note> {
        match *self {
            Self::SplitAt(at) => note_ops::split_at(notes, selection, at),
            Self::SplitEvery(g) => note_ops::split_every(notes, selection, g),
            Self::Join => note_ops::join(notes, selection),
            Self::Quantize {
                grid_beats,
                strength,
            } => note_ops::quantize(notes, selection, grid_beats, strength, false),
            Self::Legato { gap_beats } => note_ops::legato(notes, selection, gap_beats),
            Self::ShiftTime(d) => note_ops::shift_time(notes, selection, d),
            Self::StretchTime {
                factor,
                anchor_beats,
            } => note_ops::stretch_time(notes, selection, factor, anchor_beats),
            Self::Transpose(s) => note_ops::transpose(notes, selection, s),
            Self::FitToScale(scale) => note_ops::fit_to_scale(notes, selection, scale),
            Self::SetChance(c) => note_ops::set_chance(notes, selection, c),
            Self::SetVelocity(v) => note_ops::set_velocity(notes, selection, v),
            Self::ScaleVelocity(f) => note_ops::scale_velocity(notes, selection, f),
            Self::VelocityRamp { from, to } => note_ops::velocity_ramp(notes, selection, from, to),
        }
    }
}
