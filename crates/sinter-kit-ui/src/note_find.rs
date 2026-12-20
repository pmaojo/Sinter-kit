//! Búsqueda de notas (note find): modo, resultados y selección en
//! el piano roll, sobre `find_notes` de la capa lógica.

use crate::app_controls::MenuItem;
use crate::piano_roll::PianoRollDoc;
use sinter_kit_logic::{find_notes, NoteQuery};

/// Qué busca el note find.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoteFindMode {
    /// Misma altura que la nota ancla.
    #[default]
    SamePitch,
    /// Fuera de la escala activa.
    OutOfScale,
    /// Velocidad baja (< 0,5).
    Soft,
    /// Con chance < 1.
    Chance,
    /// En el rango de beats del playhead ± 4.
    AroundPlayhead,
}

impl NoteFindMode {
    pub const ALL: [NoteFindMode; 5] = [
        Self::SamePitch,
        Self::OutOfScale,
        Self::Soft,
        Self::Chance,
        Self::AroundPlayhead,
    ];
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::SamePitch => "Same pitch",
            Self::OutOfScale => "Out of scale",
            Self::Soft => "Soft (vel < 64)",
            Self::Chance => "Chance < 100%",
            Self::AroundPlayhead => "Around playhead",
        }
    }
    #[must_use]
    pub fn from_name(name: &str) -> Option<NoteFindMode> {
        Some(match name {
            "same_pitch" => Self::SamePitch,
            "out_of_scale" => Self::OutOfScale,
            "soft" => Self::Soft,
            "chance" => Self::Chance,
            "around_playhead" => Self::AroundPlayhead,
            _ => return None,
        })
    }
}

/// Búsqueda de notas: modo, resultados y cursor; selecciona en el roll.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NoteFindDoc {
    pub mode: NoteFindMode,
    pub results: Vec<usize>,
    pub cursor: usize,
}

impl NoteFindDoc {
    #[must_use]
    pub fn items(&self) -> Vec<MenuItem> {
        NoteFindMode::ALL
            .iter()
            .map(|mode| MenuItem {
                checked: *mode == self.mode,
                ..MenuItem::new(mode.label())
            })
            .collect()
    }

    /// Ejecuta la búsqueda y selecciona todos los resultados.
    pub fn run(&mut self, doc: &mut PianoRollDoc) -> usize {
        let query = match self.mode {
            NoteFindMode::SamePitch => NoteQuery {
                midi: doc.selected.map(|i| doc.notes[i].midi),
                ..Default::default()
            },
            NoteFindMode::OutOfScale => NoteQuery {
                out_of_scale: doc.active_scale(),
                ..Default::default()
            },
            NoteFindMode::Soft => NoteQuery {
                velocity_range: Some((0.0, 0.5)),
                ..Default::default()
            },
            NoteFindMode::Chance => NoteQuery {
                chance_below: Some(1.0),
                ..Default::default()
            },
            NoteFindMode::AroundPlayhead => NoteQuery {
                beats_range: Some((doc.playhead_beats - 4.0, doc.playhead_beats + 4.0)),
                ..Default::default()
            },
        };
        self.results = find_notes(&doc.notes, &query);
        self.cursor = 0;
        doc.select_many(self.results.clone());
        self.results.len()
    }

    /// Salta al siguiente resultado (ancla en el roll).
    pub fn step(&mut self, doc: &mut PianoRollDoc, delta: i32) -> bool {
        if self.results.is_empty() {
            return false;
        }
        let len = self.results.len() as i32;
        self.cursor = (self.cursor as i32 + delta).rem_euclid(len) as usize;
        doc.selected = Some(self.results[self.cursor]);
        true
    }

    pub fn choose_mode(&mut self, idx: usize, doc: &mut PianoRollDoc) -> bool {
        match NoteFindMode::ALL.get(idx) {
            Some(mode) => {
                self.mode = *mode;
                self.run(doc);
                true
            }
            None => false,
        }
    }
}
