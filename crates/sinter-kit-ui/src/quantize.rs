//! Cuantización de la barra de transporte (selector segmentado).

/// Cuantización excluyente de la barra (selector segmentado).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quantize {
    Quarter,
    Eighth,
    #[default]
    Sixteenth,
    ThirtySecond,
}

impl Quantize {
    pub const ALL: [Quantize; 4] = [
        Self::Quarter,
        Self::Eighth,
        Self::Sixteenth,
        Self::ThirtySecond,
    ];
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Quarter => "1/4",
            Self::Eighth => "1/8",
            Self::Sixteenth => "1/16",
            Self::ThirtySecond => "1/32",
        }
    }
    /// Longitud de la rejilla en negras (beats).
    #[must_use]
    pub fn beats(self) -> f64 {
        match self {
            Self::Quarter => 1.0,
            Self::Eighth => 0.5,
            Self::Sixteenth => 0.25,
            Self::ThirtySecond => 0.125,
        }
    }
    #[must_use]
    pub fn from_name(name: &str) -> Option<Quantize> {
        Self::ALL.into_iter().find(|q| q.label() == name)
    }
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|q| *q == self).unwrap_or(0)
    }
}
