//! Documento: proyecto serializable, fuente de verdad de la app.
//!
//! Unidades: beats (negras), altura MIDI, velocidad/chance y
//! automatización 0..=1. La UI proyecta este modelo; no lo redefine.

use crate::time::{LoopRegion, Tempo, TimeSignature};
use serde::{Deserialize, Serialize};

/// Una nota. Vive aquí (lógica) y `sinter-kit-ui` la re-exporta para su
/// piano roll: una sola semántica de nota.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub start_beats: f32,
    pub len_beats: f32,
    pub midi: u8,
    /// Velocidad 0..=1.
    pub velocity: f32,
    /// Probabilidad de sonar en cada pasada 0..=1 (chance de DAW).
    #[serde(default = "default_chance", skip_serializing_if = "chance_is_full")]
    pub chance: f32,
}

fn default_chance() -> f32 {
    1.0
}
fn chance_is_full(chance: &f32) -> bool {
    *chance >= 1.0
}

impl Note {
    #[must_use]
    pub fn new(start_beats: f32, len_beats: f32, midi: u8, velocity: f32) -> Self {
        Self {
            start_beats,
            len_beats,
            midi,
            velocity,
            chance: 1.0,
        }
    }
    #[must_use]
    pub fn end_beats(&self) -> f32 {
        self.start_beats + self.len_beats
    }
    #[must_use]
    pub fn contains(&self, beat: f32, midi: u8) -> bool {
        midi == self.midi && beat >= self.start_beats && beat < self.end_beats()
    }
}

/// Punto de automatización: valor normalizado en un beat.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AutomationPoint {
    pub beat: f32,
    pub value: f32,
}

/// Lane de automatización de un parámetro, puntos ordenados por beat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomationLane {
    /// Identidad del parámetro, p. ej. `filter.cutoff`.
    pub param: String,
    pub points: Vec<AutomationPoint>,
}

impl AutomationLane {
    #[must_use]
    pub fn new(param: &str) -> Self {
        Self {
            param: param.into(),
            points: Vec::new(),
        }
    }
    /// Inserta o sustituye el punto en ese beat, manteniendo el orden.
    pub fn set_point(&mut self, beat: f32, value: f32) {
        let point = AutomationPoint {
            beat: beat.max(0.0),
            value: value.clamp(0.0, 1.0),
        };
        match self
            .points
            .binary_search_by(|p| p.beat.total_cmp(&point.beat))
        {
            Ok(i) => self.points[i] = point,
            Err(i) => self.points.insert(i, point),
        }
    }
    /// Valor interpolado linealmente; fuera del rango, el extremo.
    #[must_use]
    pub fn value_at(&self, beat: f32) -> Option<f32> {
        let first = self.points.first()?;
        if beat <= first.beat {
            return Some(first.value);
        }
        for pair in self.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if beat <= b.beat {
                let t = (beat - a.beat) / (b.beat - a.beat).max(f32::EPSILON);
                return Some(a.value + (b.value - a.value) * t);
            }
        }
        self.points.last().map(|p| p.value)
    }
}

/// Clip en una pista: notas y/o referencia a audio, nunca muestras.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    pub id: u64,
    pub name: String,
    pub start_beats: f32,
    pub len_beats: f32,
    /// Color RGBA de presentación; dato, no tipo de UI.
    pub color: [u8; 4],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    /// Ruta o identificador del audio, si el clip es de audio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_ref: Option<String>,
}

impl Clip {
    #[must_use]
    pub fn end_beats(&self) -> f32 {
        self.start_beats + self.len_beats
    }
}

/// Pista del proyecto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub id: u64,
    pub name: String,
    pub color: [u8; 4],
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub solo: bool,
    #[serde(default)]
    pub armed: bool,
    /// Canal MIDI de entrada 0..=15; `None` = todos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub midi_channel: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clips: Vec<Clip>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub automation: Vec<AutomationLane>,
}

impl Track {
    #[must_use]
    pub fn new(id: u64, name: &str) -> Self {
        Self {
            id,
            name: name.into(),
            color: [200, 120, 60, 255],
            muted: false,
            solo: false,
            armed: false,
            midi_channel: None,
            clips: Vec::new(),
            automation: Vec::new(),
        }
    }
    /// Audible según mute/solo global de la lista de pistas.
    #[must_use]
    pub fn audible(&self, any_solo: bool) -> bool {
        !self.muted && (!any_solo || self.solo)
    }
}

/// Proyecto completo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub tempo: Tempo,
    pub time_signature: TimeSignature,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_region: Option<LoopRegion>,
    #[serde(default)]
    pub tracks: Vec<Track>,
    /// Siguiente id libre para pistas/clips.
    #[serde(default = "default_next_id")]
    pub next_id: u64,
}

fn default_next_id() -> u64 {
    1
}

impl Default for Project {
    fn default() -> Self {
        Self {
            name: "Sin título".into(),
            tempo: Tempo::default(),
            time_signature: TimeSignature::default(),
            loop_region: None,
            tracks: Vec::new(),
            next_id: 1,
        }
    }
}

impl Project {
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }
    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    pub fn add_track(&mut self, name: &str) -> u64 {
        let id = self.alloc_id();
        self.tracks.push(Track::new(id, name));
        id
    }
    #[must_use]
    pub fn track(&self, id: u64) -> Option<&Track> {
        self.tracks.iter().find(|t| t.id == id)
    }
    pub fn track_mut(&mut self, id: u64) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|t| t.id == id)
    }
    #[must_use]
    pub fn any_solo(&self) -> bool {
        self.tracks.iter().any(|t| t.solo)
    }
    /// Fin del proyecto en beats según el último clip.
    #[must_use]
    pub fn end_beats(&self) -> f32 {
        self.tracks
            .iter()
            .flat_map(|t| &t.clips)
            .map(Clip::end_beats)
            .fold(0.0, f32::max)
    }
    /// Comprobaciones de cordura al cargar; errores legibles.
    pub fn validate(&self) -> Result<(), String> {
        let mut ids = std::collections::HashSet::new();
        for track in &self.tracks {
            if !ids.insert(track.id) {
                return Err(format!("id de pista duplicado: {}", track.id));
            }
            if track.midi_channel.is_some_and(|c| c > 15) {
                return Err(format!("canal MIDI fuera de rango en «{}»", track.name));
            }
            for clip in &track.clips {
                if clip.len_beats <= 0.0 || clip.start_beats < 0.0 {
                    return Err(format!("clip «{}» con rango inválido", clip.name));
                }
                for note in &clip.notes {
                    if note.len_beats <= 0.0
                        || !(0.0..=1.0).contains(&note.velocity)
                        || !(0.0..=1.0).contains(&note.chance)
                    {
                        return Err(format!("nota inválida en clip «{}»", clip.name));
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automation_interpolates_and_orders() {
        let mut lane = AutomationLane::new("filter.cutoff");
        lane.set_point(4.0, 1.0);
        lane.set_point(0.0, 0.0);
        lane.set_point(4.0, 0.5);
        assert_eq!(lane.points.len(), 2);
        assert_eq!(lane.value_at(2.0), Some(0.25));
        assert_eq!(lane.value_at(99.0), Some(0.5));
        assert_eq!(AutomationLane::new("x").value_at(0.0), None);
    }

    #[test]
    fn project_ids_solo_and_validation() {
        let mut p = Project::new("Demo");
        let a = p.add_track("Bajo");
        let b = p.add_track("Voz");
        assert_ne!(a, b);
        p.track_mut(b).unwrap().solo = true;
        assert!(p.any_solo());
        assert!(!p.track(a).unwrap().audible(true));
        assert!(p.track(b).unwrap().audible(true));
        assert!(p.validate().is_ok());
        p.tracks[1].id = a;
        assert!(p.validate().is_err());
    }
}
