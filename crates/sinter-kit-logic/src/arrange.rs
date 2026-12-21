//! Compilación del arreglo lineal (`Project` → eventos ordenados por beat)
//! y mapeo de marcadores *warp* (beat ↔ muestra).

use crate::document::Project;
use serde::{Deserialize, Serialize};

/// Evento compilado de nota listo para planificarse por ventana de beats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompiledNoteEvent {
    pub beat: f64,
    pub track_id: u64,
    pub note: u8,
    pub velocity: f32,
    pub is_note_on: bool,
}

/// Arreglo compilado e inmutable para reproducción eficiente por bloques.
#[derive(Debug, Clone, Default)]
pub struct CompiledArrangement {
    events: Vec<CompiledNoteEvent>,
}

impl CompiledArrangement {
    /// Compila todas las pistas activas del proyecto en eventos NoteOn/NoteOff
    /// ordenados por beat (con NoteOff antes de NoteOn en el mismo instante).
    #[must_use]
    pub fn compile(project: &Project) -> Self {
        let mut events = Vec::new();
        let any_solo = project.any_solo();
        for track in &project.tracks {
            if !track.audible(any_solo) {
                continue;
            }
            for clip in &track.clips {
                let clip_start = f64::from(clip.start_beats);
                let clip_end = clip_start + f64::from(clip.len_beats);
                for note in &clip.notes {
                    let start = clip_start + f64::from(note.start_beats);
                    if start >= clip_end {
                        continue;
                    }
                    let end = (start + f64::from(note.len_beats)).min(clip_end);
                    events.push(CompiledNoteEvent {
                        beat: start,
                        track_id: track.id,
                        note: note.midi,
                        velocity: note.velocity.clamp(0.0, 1.0),
                        is_note_on: true,
                    });
                    events.push(CompiledNoteEvent {
                        beat: end,
                        track_id: track.id,
                        note: note.midi,
                        velocity: 0.0,
                        is_note_on: false,
                    });
                }
            }
        }
        events.sort_by(|a, b| {
            a.beat
                .total_cmp(&b.beat)
                .then_with(|| a.is_note_on.cmp(&b.is_note_on))
                .then_with(|| a.track_id.cmp(&b.track_id))
                .then_with(|| a.note.cmp(&b.note))
        });
        Self { events }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Devuelve todos los eventos en el intervalo semiabierto `[start, end)`.
    #[must_use]
    pub fn events_in_range(&self, start_beat: f64, end_beat: f64) -> &[CompiledNoteEvent] {
        let lo = self.events.partition_point(|e| e.beat < start_beat);
        let hi = self.events.partition_point(|e| e.beat < end_beat);
        &self.events[lo..hi]
    }
}

/// Marcador *warp* que ancla un beat musical a una posición de muestra.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WarpMarker {
    pub beat: f64,
    pub sample: f64,
}

/// Interpola linealmente la posición de muestra para `beat` usando marcadores
/// *warp* ordenados por `beat`. Si hay menos de 2 marcadores usa `bpm`/`sample_rate`.
#[must_use]
pub fn warp_beat_to_sample(markers: &[WarpMarker], beat: f64, bpm: f64, sample_rate: f64) -> f64 {
    if markers.len() < 2 {
        let samples_per_beat = sample_rate * 60.0 / bpm.max(1.0);
        return (beat * samples_per_beat).max(0.0);
    }
    if beat <= markers[0].beat {
        let span_b = (markers[1].beat - markers[0].beat).max(f64::EPSILON);
        let slope = (markers[1].sample - markers[0].sample) / span_b;
        return (markers[0].sample + (beat - markers[0].beat) * slope).max(0.0);
    }
    for pair in markers.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if beat <= b.beat {
            let t = (beat - a.beat) / (b.beat - a.beat).max(f64::EPSILON);
            return (a.sample + (b.sample - a.sample) * t).max(0.0);
        }
    }
    let last = markers[markers.len() - 1];
    let prev = markers[markers.len() - 2];
    let slope = (last.sample - prev.sample) / (last.beat - prev.beat).max(f64::EPSILON);
    (last.sample + (beat - last.beat) * slope).max(0.0)
}
