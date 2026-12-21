//! Armonía genérica: calidades de acorde, armonizador diatónico y
//! progresiones por grados romanos. Sin bancos de acordes con nombre
//! propietario: solo teoría musical estándar.

use crate::sequencer::Scale;

/// Calidad de acorde como intervalos en semitonos desde la raíz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordQuality {
    Major,
    Minor,
    Diminished,
    Augmented,
    Sus2,
    Sus4,
    Major7,
    Minor7,
    Dominant7,
    HalfDiminished7,
    Diminished7,
    Power,
}

impl ChordQuality {
    #[must_use]
    pub fn intervals(self) -> &'static [u8] {
        match self {
            Self::Major => &[0, 4, 7],
            Self::Minor => &[0, 3, 7],
            Self::Diminished => &[0, 3, 6],
            Self::Augmented => &[0, 4, 8],
            Self::Sus2 => &[0, 2, 7],
            Self::Sus4 => &[0, 5, 7],
            Self::Major7 => &[0, 4, 7, 11],
            Self::Minor7 => &[0, 3, 7, 10],
            Self::Dominant7 => &[0, 4, 7, 10],
            Self::HalfDiminished7 => &[0, 3, 6, 10],
            Self::Diminished7 => &[0, 3, 6, 9],
            Self::Power => &[0, 7],
        }
    }

    /// Sufijo de cifrado americano (`""`, `"m"`, `"7"`…).
    #[must_use]
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Major => "",
            Self::Minor => "m",
            Self::Diminished => "dim",
            Self::Augmented => "aug",
            Self::Sus2 => "sus2",
            Self::Sus4 => "sus4",
            Self::Major7 => "maj7",
            Self::Minor7 => "m7",
            Self::Dominant7 => "7",
            Self::HalfDiminished7 => "m7b5",
            Self::Diminished7 => "dim7",
            Self::Power => "5",
        }
    }

    /// Reconoce la calidad a partir de clases de altura relativas a la raíz.
    #[must_use]
    pub fn from_intervals(intervals: &[u8]) -> Option<Self> {
        const ALL: [ChordQuality; 12] = [
            ChordQuality::Major,
            ChordQuality::Minor,
            ChordQuality::Diminished,
            ChordQuality::Augmented,
            ChordQuality::Sus2,
            ChordQuality::Sus4,
            ChordQuality::Major7,
            ChordQuality::Minor7,
            ChordQuality::Dominant7,
            ChordQuality::HalfDiminished7,
            ChordQuality::Diminished7,
            ChordQuality::Power,
        ];
        ALL.into_iter().find(|q| q.intervals() == intervals)
    }
}

/// Acorde concreto: raíz MIDI + calidad + inversión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub root: u8,
    pub quality: ChordQuality,
    /// Número de notas graves subidas una octava.
    pub inversion: u8,
}

impl Chord {
    #[must_use]
    pub fn new(root: u8, quality: ChordQuality) -> Self {
        Self {
            root,
            quality,
            inversion: 0,
        }
    }

    #[must_use]
    pub fn with_inversion(mut self, inversion: u8) -> Self {
        self.inversion = inversion;
        self
    }

    /// Notas MIDI ascendentes (recortadas a 0..=127).
    #[must_use]
    pub fn notes(&self) -> Vec<u8> {
        let mut notes: Vec<i32> = self
            .quality
            .intervals()
            .iter()
            .map(|&i| i32::from(self.root) + i32::from(i))
            .collect();
        for k in 0..usize::from(self.inversion) {
            let idx = k % notes.len();
            notes[idx] += 12;
        }
        notes.sort_unstable();
        notes.into_iter().map(|n| n.clamp(0, 127) as u8).collect()
    }

    /// Nombre con cifrado americano (`"C#m7"`).
    #[must_use]
    pub fn name(&self) -> String {
        const NAMES: [&str; 12] = [
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ];
        format!(
            "{}{}",
            NAMES[usize::from(self.root % 12)],
            self.quality.symbol()
        )
    }
}

/// Acorde diatónico del grado `degree` (0-based) de `scale`, apilando
/// terceras dentro de la escala; `size` 3 = tríada, 4 = cuatríada.
#[must_use]
pub fn harmonize(scale: &Scale, base: u8, degree: i32, size: usize) -> Vec<u8> {
    (0..size.max(1) as i32)
        .map(|k| scale.degree(base, degree + 2 * k))
        .collect()
}

/// Detecta el acorde diatónico (tríada o cuatríada) del grado en `scale`.
#[must_use]
pub fn diatonic_chord(scale: &Scale, base: u8, degree: i32, sevenths: bool) -> Option<Chord> {
    let notes = harmonize(scale, base, degree, if sevenths { 4 } else { 3 });
    let root = *notes.first()?;
    let rel: Vec<u8> = notes.iter().map(|n| n - root).collect();
    ChordQuality::from_intervals(&rel).map(|q| Chord::new(root, q))
}

/// Parsea un grado romano (`"I"`, `"vi"`, `"bVII"`, `"V7"`) a índice de
/// grado 0-based y si pide séptima. Las mayúsculas/minúsculas solo
/// documentan la calidad: la calidad real sale de la escala.
#[must_use]
pub fn parse_roman(token: &str) -> Option<(i32, bool)> {
    let sevenths = token.ends_with('7');
    let core = token.trim_end_matches('7').to_ascii_uppercase();
    let degree = match core.as_str() {
        "I" => 0,
        "II" => 1,
        "III" => 2,
        "IV" => 3,
        "V" => 4,
        "VI" => 5,
        "VII" => 6,
        _ => return None,
    };
    Some((degree, sevenths))
}

/// Progresión desde grados romanos separados por espacios o guiones
/// (`"I-V-vi-IV"`). Devuelve `None` si algún token no es válido.
#[must_use]
pub fn progression(scale: &Scale, base: u8, romans: &str) -> Option<Vec<Chord>> {
    romans
        .split(|c: char| c == '-' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .map(|t| {
            let (deg, sev) = parse_roman(t)?;
            diatonic_chord(scale, base, deg, sev)
        })
        .collect()
}

/// Conducción de voces mínima: elige la inversión de `next` cuya suma de
/// distancias a `prev` es menor (mismo número de voces).
#[must_use]
pub fn voice_lead(prev: &[u8], next: Chord) -> Chord {
    let voices = next.quality.intervals().len() as u8;
    (0..voices)
        .map(|inv| next.with_inversion(inv))
        .min_by_key(|c| {
            c.notes()
                .iter()
                .zip(prev)
                .map(|(a, b)| (i32::from(*a) - i32::from(*b)).unsigned_abs())
                .sum::<u32>()
        })
        .unwrap_or(next)
}
