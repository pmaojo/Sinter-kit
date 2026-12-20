//! Sound readout: lectura viva de un valor de sonido (nivel, Hz,
//! nota, tempo…) con peak hold, historia para sparkline y umbral de
//! aviso. El formato sale de `ValueFormat`; el valor real lo empuja
//! el host con `push`, aquí solo se lee y se recuerda.

use crate::editors::note_name;
use crate::value_format::ValueFormat;

/// Documento de una lectura de sonido.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundReadoutDoc {
    pub label: String,
    pub format: ValueFormat,
    pub unit: String,
    pub decimals: u8,
    /// Valor actual (real, en la unidad del formato).
    pub value: f64,
    /// Pico retenido y su edad en segundos.
    pub peak: f64,
    peak_age_s: f32,
    /// Historia reciente normalizada 0..=1 para el sparkline.
    pub history: Vec<f32>,
    /// Rango que normaliza historia y barra.
    pub range: (f64, f64),
    /// Umbral de aviso (clip): por encima, la lectura se marca.
    pub warn_above: Option<f64>,
}

impl Default for SoundReadoutDoc {
    fn default() -> Self {
        Self::new("LEVEL", ValueFormat::LevelDb)
    }
}

impl SoundReadoutDoc {
    /// Segundos que el pico se retiene antes de caer.
    pub const PEAK_HOLD_S: f32 = 1.5;
    pub const HISTORY_LEN: usize = 96;

    #[must_use]
    pub fn new(label: &str, format: ValueFormat) -> Self {
        let (range, warn_above, value) = match format {
            ValueFormat::LevelDb => ((-60.0, 6.0), Some(0.0), -60.0),
            ValueFormat::Frequency => ((20.0, 20_000.0), None, 440.0),
            ValueFormat::Tempo => ((40.0, 240.0), None, 120.0),
            ValueFormat::Percent => ((0.0, 1.0), Some(0.95), 0.0),
            _ => ((0.0, 1.0), None, 0.0),
        };
        Self {
            label: label.into(),
            format,
            unit: String::new(),
            decimals: 1,
            value,
            peak: value,
            peak_age_s: 0.0,
            history: Vec::new(),
            range,
            warn_above,
        }
    }

    /// Empuja un valor del host con el dt desde el anterior.
    pub fn push(&mut self, value: f64, dt_s: f32) {
        self.value = value;
        if value >= self.peak {
            self.peak = value;
            self.peak_age_s = 0.0;
        } else {
            self.peak_age_s += dt_s.max(0.0);
            if self.peak_age_s > Self::PEAK_HOLD_S {
                // Caída suave hacia el valor actual.
                let fall = (self.range.1 - self.range.0) * f64::from(dt_s.max(0.0)) * 0.25;
                self.peak = (self.peak - fall).max(value);
            }
        }
        self.history.push(self.normalized(value));
        if self.history.len() > Self::HISTORY_LEN {
            self.history.remove(0);
        }
    }

    /// Normaliza al rango (logarítmico en frecuencia).
    #[must_use]
    pub fn normalized(&self, value: f64) -> f32 {
        let (lo, hi) = self.range;
        let t = if self.format == ValueFormat::Frequency && lo > 0.0 {
            (value.max(lo).ln() - lo.ln()) / (hi.ln() - lo.ln())
        } else {
            (value - lo) / (hi - lo).max(f64::EPSILON)
        };
        t.clamp(0.0, 1.0) as f32
    }

    #[must_use]
    pub fn text(&self) -> String {
        self.format.format(self.value, self.decimals, &self.unit)
    }
    #[must_use]
    pub fn peak_text(&self) -> String {
        self.format.format(self.peak, self.decimals, &self.unit)
    }
    #[must_use]
    pub fn warning(&self) -> bool {
        self.warn_above.is_some_and(|w| self.value > w)
    }
    pub fn reset_peak(&mut self) {
        self.peak = self.value;
        self.peak_age_s = 0.0;
    }
}

/// Lectura de nota con cents: `A4 +12¢` (para afinación/cursor).
#[must_use]
pub fn note_readout(midi: u8, cents: f32) -> String {
    if cents.abs() < 0.5 {
        note_name(midi)
    } else {
        format!("{} {:+.0}¢", note_name(midi), cents)
    }
}

/// Lectura de posición de cursor: compás.beat + nota bajo el cursor.
#[must_use]
pub fn cursor_readout(beat: f32, beats_per_bar: u32, midi: Option<u8>) -> String {
    let bar = (beat.max(0.0) / beats_per_bar.max(1) as f32).floor() as u32 + 1;
    let in_bar = beat.max(0.0) % beats_per_bar.max(1) as f32 + 1.0;
    match midi {
        Some(m) => format!("{bar}.{in_bar:.2} · {}", note_name(m)),
        None => format!("{bar}.{in_bar:.2}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peak_hold_history_and_warning() {
        let mut doc = SoundReadoutDoc::default();
        doc.push(-12.0, 0.1);
        doc.push(2.0, 0.1);
        assert!(doc.warning(), "sobre 0 dB avisa");
        assert_eq!(doc.peak, 2.0);
        doc.push(-20.0, 0.5);
        assert_eq!(doc.peak, 2.0, "pico retenido");
        doc.push(-20.0, 2.0);
        assert!(doc.peak < 2.0, "tras el hold, el pico cae");
        assert_eq!(doc.history.len(), 4);
        assert_eq!(note_readout(69, 12.0), "A4 +12¢");
        assert_eq!(cursor_readout(5.5, 4, Some(60)), "2.2.50 · C4");
    }
}
