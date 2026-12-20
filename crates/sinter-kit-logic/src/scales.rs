//! Catálogo de escalas para el menú de escala y el ajuste de notas
//! (fit-to-scale): modos, menores armónica/melódica, pentatónicas,
//! blues, tonos enteros y cromática. `Scale` vive en `sequencer`;
//! aquí solo el catálogo con nombre y la pertenencia.

use crate::sequencer::Scale;

/// Escala con nombre del catálogo (menú de escala).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScaleKind {
    #[default]
    Major,
    Minor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    Locrian,
    HarmonicMinor,
    MelodicMinor,
    MajorPentatonic,
    MinorPentatonic,
    Blues,
    WholeTone,
    Chromatic,
}

impl ScaleKind {
    pub const ALL: [ScaleKind; 14] = [
        Self::Major,
        Self::Minor,
        Self::Dorian,
        Self::Phrygian,
        Self::Lydian,
        Self::Mixolydian,
        Self::Locrian,
        Self::HarmonicMinor,
        Self::MelodicMinor,
        Self::MajorPentatonic,
        Self::MinorPentatonic,
        Self::Blues,
        Self::WholeTone,
        Self::Chromatic,
    ];

    /// Nombre de menú.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Major => "Major",
            Self::Minor => "Minor",
            Self::Dorian => "Dorian",
            Self::Phrygian => "Phrygian",
            Self::Lydian => "Lydian",
            Self::Mixolydian => "Mixolydian",
            Self::Locrian => "Locrian",
            Self::HarmonicMinor => "Harmonic Minor",
            Self::MelodicMinor => "Melodic Minor",
            Self::MajorPentatonic => "Major Pentatonic",
            Self::MinorPentatonic => "Minor Pentatonic",
            Self::Blues => "Blues",
            Self::WholeTone => "Whole Tone",
            Self::Chromatic => "Chromatic",
        }
    }

    /// Nombre DSL/YAML (`snake_case`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Major => "major",
            Self::Minor => "minor",
            Self::Dorian => "dorian",
            Self::Phrygian => "phrygian",
            Self::Lydian => "lydian",
            Self::Mixolydian => "mixolydian",
            Self::Locrian => "locrian",
            Self::HarmonicMinor => "harmonic_minor",
            Self::MelodicMinor => "melodic_minor",
            Self::MajorPentatonic => "major_pentatonic",
            Self::MinorPentatonic => "minor_pentatonic",
            Self::Blues => "blues",
            Self::WholeTone => "whole_tone",
            Self::Chromatic => "chromatic",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<ScaleKind> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Intervalos desde la raíz, en semitonos.
    #[must_use]
    pub fn intervals(self) -> &'static [u8] {
        match self {
            Self::Major => &[0, 2, 4, 5, 7, 9, 11],
            Self::Minor => &[0, 2, 3, 5, 7, 8, 10],
            Self::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            Self::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            Self::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            Self::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            Self::Locrian => &[0, 1, 3, 5, 6, 8, 10],
            Self::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
            Self::MelodicMinor => &[0, 2, 3, 5, 7, 9, 11],
            Self::MajorPentatonic => &[0, 2, 4, 7, 9],
            Self::MinorPentatonic => &[0, 3, 5, 7, 10],
            Self::Blues => &[0, 3, 5, 6, 7, 10],
            Self::WholeTone => &[0, 2, 4, 6, 8, 10],
            Self::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        }
    }

    /// La escala sobre una raíz (clase de altura 0..=11 o nota MIDI).
    #[must_use]
    pub fn scale(self, root: u8) -> Scale {
        Scale {
            root: root % 12,
            intervals: self.intervals(),
        }
    }
}

impl Scale {
    /// ¿Pertenece la nota a la escala?
    #[must_use]
    pub fn contains(&self, note: u8) -> bool {
        let pc = (i32::from(note) - i32::from(self.root)).rem_euclid(12) as u8;
        self.intervals.contains(&pc)
    }

    /// Clases de altura de la escala, ordenadas.
    #[must_use]
    pub fn pitch_classes(&self) -> Vec<u8> {
        let mut pcs: Vec<u8> = self
            .intervals
            .iter()
            .map(|i| (self.root + i) % 12)
            .collect();
        pcs.sort_unstable();
        pcs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_names_and_membership() {
        for kind in ScaleKind::ALL {
            assert_eq!(ScaleKind::from_name(kind.name()), Some(kind));
            assert!(kind.scale(0).contains(60), "la raíz siempre está");
        }
        let c_major = ScaleKind::Major.scale(0);
        assert!(c_major.contains(64) && !c_major.contains(63));
        assert_eq!(c_major.pitch_classes(), vec![0, 2, 4, 5, 7, 9, 11]);
        let a_minor = ScaleKind::Minor.scale(9);
        assert!(a_minor.contains(57) && a_minor.contains(64));
        assert_eq!(ScaleKind::Blues.intervals().len(), 6);
        assert!(ScaleKind::from_name("nope").is_none());
    }
}
