//! Tiempo musical: tempo, compás y conversiones beats/segundos/muestras.

use serde::{Deserialize, Serialize};

/// Tempo en pulsos por minuto, acotado a un rango musical útil.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tempo {
    bpm: f64,
}

impl Tempo {
    pub const MIN_BPM: f64 = 20.0;
    pub const MAX_BPM: f64 = 400.0;

    #[must_use]
    pub fn new(bpm: f64) -> Self {
        Self {
            bpm: if bpm.is_finite() {
                bpm.clamp(Self::MIN_BPM, Self::MAX_BPM)
            } else {
                120.0
            },
        }
    }
    #[must_use]
    pub fn bpm(self) -> f64 {
        self.bpm
    }
    #[must_use]
    pub fn seconds_per_beat(self) -> f64 {
        60.0 / self.bpm
    }
    #[must_use]
    pub fn beats_to_seconds(self, beats: f64) -> f64 {
        beats * self.seconds_per_beat()
    }
    #[must_use]
    pub fn seconds_to_beats(self, seconds: f64) -> f64 {
        seconds / self.seconds_per_beat()
    }
    #[must_use]
    pub fn beats_to_samples(self, beats: f64, sample_rate: f64) -> f64 {
        self.beats_to_seconds(beats) * sample_rate
    }
    #[must_use]
    pub fn samples_to_beats(self, samples: f64, sample_rate: f64) -> f64 {
        self.seconds_to_beats(samples / sample_rate)
    }
}

impl Default for Tempo {
    fn default() -> Self {
        Self::new(120.0)
    }
}

/// Compás: numerador pulsos de denominador (4 = negra).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeSignature {
    pub numerator: u8,
    pub denominator: u8,
}

impl TimeSignature {
    #[must_use]
    pub fn new(numerator: u8, denominator: u8) -> Self {
        Self {
            numerator: numerator.clamp(1, 32),
            denominator: if denominator.is_power_of_two() {
                denominator.clamp(1, 32)
            } else {
                4
            },
        }
    }
    /// Longitud del compás en negras (beats).
    #[must_use]
    pub fn beats_per_bar(self) -> f64 {
        f64::from(self.numerator) * 4.0 / f64::from(self.denominator)
    }
}

impl Default for TimeSignature {
    fn default() -> Self {
        Self::new(4, 4)
    }
}

/// Posición descompuesta compás.tiempo.semicorchea (base 1, como en un DAW).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicalPosition {
    pub bar: u64,
    pub beat: u8,
    pub sixteenth: u8,
}

impl MusicalPosition {
    #[must_use]
    pub fn from_beats(beats: f64, sig: TimeSignature) -> Self {
        let beats = beats.max(0.0);
        let per_bar = sig.beats_per_bar();
        let bar = (beats / per_bar).floor();
        let in_bar = beats - bar * per_bar;
        let beat_len = 4.0 / f64::from(sig.denominator);
        let beat = (in_bar / beat_len).floor();
        let sixteenth = ((in_bar - beat * beat_len) / (beat_len / 4.0)).floor();
        Self {
            bar: bar as u64 + 1,
            beat: beat as u8 + 1,
            sixteenth: (sixteenth as u8).min(3) + 1,
        }
    }
    #[must_use]
    pub fn to_beats(self, sig: TimeSignature) -> f64 {
        let beat_len = 4.0 / f64::from(sig.denominator);
        (self.bar.saturating_sub(1)) as f64 * sig.beats_per_bar()
            + f64::from(self.beat.saturating_sub(1)) * beat_len
            + f64::from(self.sixteenth.saturating_sub(1)) * beat_len / 4.0
    }
}

/// Región de loop en beats `[inicio, fin)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LoopRegion {
    pub start_beats: f64,
    pub end_beats: f64,
}

impl LoopRegion {
    #[must_use]
    pub fn new(start_beats: f64, end_beats: f64) -> Option<Self> {
        (end_beats > start_beats && start_beats >= 0.0).then_some(Self {
            start_beats,
            end_beats,
        })
    }
    #[must_use]
    pub fn len_beats(self) -> f64 {
        self.end_beats - self.start_beats
    }
    /// Envuelve una posición dentro del loop; devuelve también las vueltas.
    #[must_use]
    pub fn wrap(self, beats: f64) -> (f64, u64) {
        if beats < self.end_beats {
            return (beats, 0);
        }
        let over = beats - self.start_beats;
        let wraps = (over / self.len_beats()).floor();
        (
            self.start_beats + over - wraps * self.len_beats(),
            wraps as u64,
        )
    }
}

/// Tap tempo: alimenta instantes (segundos monotónicos) y estima el BPM.
#[derive(Debug, Default)]
pub struct TapTempo {
    taps: Vec<f64>,
}

impl TapTempo {
    /// Hueco mayor que esto reinicia la serie.
    pub const RESET_GAP_S: f64 = 2.0;

    /// Registra un tap; devuelve el tempo estimado desde el segundo tap.
    pub fn tap(&mut self, now_s: f64) -> Option<Tempo> {
        if self
            .taps
            .last()
            .is_some_and(|&last| now_s - last > Self::RESET_GAP_S)
        {
            self.taps.clear();
        }
        self.taps.push(now_s);
        if self.taps.len() > 8 {
            self.taps.remove(0);
        }
        if self.taps.len() < 2 {
            return None;
        }
        let span = self.taps.last()? - self.taps.first()?;
        let intervals = (self.taps.len() - 1) as f64;
        (span > 0.0).then(|| Tempo::new(60.0 * intervals / span))
    }
    pub fn reset(&mut self) {
        self.taps.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_round_trip() {
        let t = Tempo::new(120.0);
        assert!((t.beats_to_seconds(4.0) - 2.0).abs() < 1e-9);
        assert!((t.seconds_to_beats(2.0) - 4.0).abs() < 1e-9);
        assert!((t.beats_to_samples(1.0, 48_000.0) - 24_000.0).abs() < 1e-6);
        assert!((t.samples_to_beats(24_000.0, 48_000.0) - 1.0).abs() < 1e-9);
        assert_eq!(Tempo::new(f64::NAN).bpm(), 120.0);
        assert_eq!(Tempo::new(9_999.0).bpm(), Tempo::MAX_BPM);
    }

    #[test]
    fn position_bars_beats_sixteenths() {
        let sig = TimeSignature::new(4, 4);
        let pos = MusicalPosition::from_beats(4.0 + 2.0 + 0.5, sig);
        assert_eq!((pos.bar, pos.beat, pos.sixteenth), (2, 3, 3));
        assert!((pos.to_beats(sig) - 6.5).abs() < 1e-9);
        let sig34 = TimeSignature::new(3, 4);
        assert_eq!(MusicalPosition::from_beats(3.0, sig34).bar, 2);
    }

    #[test]
    fn loop_wraps_and_tap_tempo() {
        let lp = LoopRegion::new(4.0, 8.0).unwrap();
        assert_eq!(lp.wrap(7.5), (7.5, 0));
        assert_eq!(lp.wrap(9.0), (5.0, 1));
        assert!(LoopRegion::new(8.0, 4.0).is_none());

        let mut tap = TapTempo::default();
        assert!(tap.tap(0.0).is_none());
        assert!((tap.tap(0.5).unwrap().bpm() - 120.0).abs() < 1e-9);
        assert!((tap.tap(1.0).unwrap().bpm() - 120.0).abs() < 1e-9);
        assert!(tap.tap(10.0).is_none(), "hueco largo reinicia");
    }
}
