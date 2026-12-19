//! Timeline/arranger: pistas con clips, regla de compases, loop region
//! y edición de clips con snap. Coordenadas en beats.

use crate::color::Color;
use crate::editors::BeatView;

/// Un clip en una pista.
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub start_beats: f32,
    pub len_beats: f32,
    pub name: String,
    pub color: Color,
}

impl Clip {
    #[must_use]
    pub fn new(start_beats: f32, len_beats: f32, name: &str, color: Color) -> Self {
        Self {
            start_beats: start_beats.max(0.0),
            len_beats: len_beats.max(0.25),
            name: name.into(),
            color,
        }
    }
    #[must_use]
    pub fn end_beats(&self) -> f32 {
        self.start_beats + self.len_beats
    }
}

/// Una pista del arranger.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub name: String,
    pub color: Color,
    pub muted: bool,
    pub clips: Vec<Clip>,
}

impl Track {
    #[must_use]
    pub fn new(name: &str, color: Color) -> Self {
        Self {
            name: name.into(),
            color,
            muted: false,
            clips: Vec::new(),
        }
    }
}

/// Documento del timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineDoc {
    pub tracks: Vec<Track>,
    pub view: BeatView,
    pub playhead_beats: f32,
    /// Región de loop `(inicio, fin)` en beats, si está activa.
    pub loop_region: Option<(f32, f32)>,
    /// Clip seleccionado `(pista, clip)`.
    pub selected: Option<(usize, usize)>,
}

impl Default for TimelineDoc {
    fn default() -> Self {
        Self {
            tracks: Vec::new(),
            view: BeatView {
                px_per_beat: 30.0,
                snap_beats: 1.0,
                ..BeatView::default()
            },
            playhead_beats: 0.0,
            loop_region: None,
            selected: None,
        }
    }
}

impl TimelineDoc {
    /// Clip bajo un punto: `(pista, clip)`.
    #[must_use]
    pub fn clip_at(&self, beat: f32, track: usize) -> Option<(usize, usize)> {
        let track_doc = self.tracks.get(track)?;
        track_doc
            .clips
            .iter()
            .rposition(|c| beat >= c.start_beats && beat < c.end_beats())
            .map(|clip| (track, clip))
    }
    /// Mueve un clip con snap, también entre pistas.
    pub fn move_clip(&mut self, track: usize, clip: usize, beat: f32, to_track: usize) {
        if to_track >= self.tracks.len()
            || clip >= self.tracks.get(track).map_or(0, |t| t.clips.len())
        {
            return;
        }
        let start = self.view.snap(beat);
        if track == to_track {
            self.tracks[track].clips[clip].start_beats = start;
            self.selected = Some((track, clip));
        } else {
            let mut moved = self.tracks[track].clips.remove(clip);
            moved.start_beats = start;
            self.tracks[to_track].clips.push(moved);
            self.selected = Some((to_track, self.tracks[to_track].clips.len() - 1));
        }
    }
    /// Redimensiona por el borde derecho con snap y mínimo de rejilla.
    pub fn resize_clip(&mut self, track: usize, clip: usize, end_beat: f32) {
        let view = self.view;
        if let Some(c) = self
            .tracks
            .get_mut(track)
            .and_then(|t| t.clips.get_mut(clip))
        {
            let end = view.snap(end_beat).max(c.start_beats + view.snap_beats);
            c.len_beats = end - c.start_beats;
            self.selected = Some((track, clip));
        }
    }
    /// Borra un clip.
    pub fn delete_clip(&mut self, track: usize, clip: usize) -> bool {
        let Some(t) = self.tracks.get_mut(track) else {
            return false;
        };
        if clip >= t.clips.len() {
            return false;
        }
        t.clips.remove(clip);
        if self.selected == Some((track, clip)) {
            self.selected = None;
        }
        true
    }
    /// Fija la región de loop con snap; `None` si queda vacía.
    pub fn set_loop(&mut self, start_beats: f32, end_beats: f32) {
        let (a, b) = (self.view.snap(start_beats), self.view.snap(end_beats));
        self.loop_region = (b > a).then_some((a, b));
    }
    /// Fin del arreglo en beats.
    #[must_use]
    pub fn len_beats(&self) -> f32 {
        self.tracks
            .iter()
            .flat_map(|t| t.clips.iter())
            .map(Clip::end_beats)
            .fold(0.0, f32::max)
    }
}
