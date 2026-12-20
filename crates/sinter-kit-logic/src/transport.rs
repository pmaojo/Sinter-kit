//! Transporte: máquina de estados play/stop/record y avance de posición.
//!
//! Semántica DAW habitual: `stop` detiene donde está; un segundo `stop`
//! ya detenido vuelve al inicio. `record` arranca reproduciendo y
//! grabando. El avance respeta la región de loop si está activa.

use crate::time::{LoopRegion, Tempo};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransportState {
    #[default]
    Stopped,
    Playing,
    Recording,
}

#[derive(Debug, Clone)]
pub struct Transport {
    state: TransportState,
    position_beats: f64,
    pub tempo: Tempo,
    pub loop_region: Option<LoopRegion>,
    /// Región de punch: grabando, solo se graba dentro de ella.
    pub punch_region: Option<LoopRegion>,
    /// Count-in en beats: al grabar desde parado, la posición arranca
    /// ese tanto antes (pre-roll) y no se graba hasta cruzar el inicio.
    pub count_in_beats: f64,
}

impl Default for Transport {
    fn default() -> Self {
        Self::new(Tempo::default())
    }
}

impl Transport {
    #[must_use]
    pub fn new(tempo: Tempo) -> Self {
        Self {
            state: TransportState::Stopped,
            position_beats: 0.0,
            tempo,
            loop_region: None,
            punch_region: None,
            count_in_beats: 0.0,
        }
    }
    #[must_use]
    pub fn state(&self) -> TransportState {
        self.state
    }
    #[must_use]
    pub fn is_moving(&self) -> bool {
        self.state != TransportState::Stopped
    }
    #[must_use]
    pub fn position_beats(&self) -> f64 {
        self.position_beats
    }
    pub fn set_position_beats(&mut self, beats: f64) {
        self.position_beats = beats.max(0.0);
    }
    /// Seek relativo en beats (sin bajar de 0).
    pub fn seek_by(&mut self, delta_beats: f64) {
        self.set_position_beats(self.position_beats + delta_beats);
    }
    /// ¿Estamos en el count-in (pre-roll antes del inicio)?
    #[must_use]
    pub fn in_count_in(&self) -> bool {
        self.is_moving() && self.position_beats < 0.0
    }
    /// Beats que faltan del count-in (0 si no hay).
    #[must_use]
    pub fn count_in_remaining_beats(&self) -> f64 {
        if self.in_count_in() {
            -self.position_beats
        } else {
            0.0
        }
    }
    /// ¿Se está grabando de verdad ahora? Estado Recording, fuera del
    /// count-in y dentro de la región de punch si la hay.
    #[must_use]
    pub fn recording_active(&self) -> bool {
        self.state == TransportState::Recording
            && self.position_beats >= 0.0
            && self.punch_region.is_none_or(|p| {
                self.position_beats >= p.start_beats && self.position_beats < p.end_beats
            })
    }

    pub fn play(&mut self) {
        if self.state == TransportState::Stopped {
            self.state = TransportState::Playing;
        }
    }
    /// Detiene; si ya estaba detenido, vuelve al inicio.
    pub fn stop(&mut self) {
        if self.state == TransportState::Stopped {
            self.position_beats = 0.0;
        } else {
            self.state = TransportState::Stopped;
        }
    }
    /// Graba: desde parado arranca (con count-in si está fijado);
    /// reproduciendo, entra en grabación (punch-in manual).
    pub fn record(&mut self) {
        if self.state == TransportState::Stopped && self.count_in_beats > 0.0 {
            self.position_beats -= self.count_in_beats;
        }
        self.state = TransportState::Recording;
    }
    /// Sale de grabación a reproducción sin detener.
    pub fn punch_out(&mut self) {
        if self.state == TransportState::Recording {
            self.state = TransportState::Playing;
        }
    }
    pub fn toggle_play(&mut self) {
        if self.is_moving() {
            self.stop();
        } else {
            self.play();
        }
    }

    /// Avanza `dt_s` segundos si se mueve. Devuelve las vueltas de loop
    /// completadas en este avance (0 sin loop o sin cruzar el final).
    pub fn advance(&mut self, dt_s: f64) -> u64 {
        if !self.is_moving() || dt_s <= 0.0 {
            return 0;
        }
        self.position_beats += self.tempo.seconds_to_beats(dt_s);
        match self.loop_region {
            Some(lp) => {
                let (wrapped, wraps) = lp.wrap(self.position_beats);
                self.position_beats = wrapped;
                wraps
            }
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_transitions() {
        let mut t = Transport::default();
        assert_eq!(t.state(), TransportState::Stopped);
        t.play();
        assert_eq!(t.state(), TransportState::Playing);
        t.record();
        assert_eq!(t.state(), TransportState::Recording);
        t.punch_out();
        assert_eq!(t.state(), TransportState::Playing);
        t.stop();
        assert_eq!(t.state(), TransportState::Stopped);
        t.record();
        assert_eq!(
            t.state(),
            TransportState::Recording,
            "record desde parado arranca"
        );
    }

    #[test]
    fn advance_stop_and_return_to_zero() {
        let mut t = Transport::new(Tempo::new(120.0));
        assert_eq!(t.advance(1.0), 0, "parado no avanza");
        t.play();
        t.advance(1.0);
        assert!((t.position_beats() - 2.0).abs() < 1e-9);
        t.stop();
        assert!(
            (t.position_beats() - 2.0).abs() < 1e-9,
            "stop conserva posición"
        );
        t.stop();
        assert_eq!(t.position_beats(), 0.0, "segundo stop vuelve al inicio");
    }

    #[test]
    fn count_in_preroll_and_punch_region() {
        let mut t = Transport::new(Tempo::new(120.0));
        t.count_in_beats = 4.0;
        t.set_position_beats(8.0);
        t.record();
        assert_eq!(t.position_beats(), 4.0, "arranca un compás antes");
        assert!(!t.in_count_in(), "pre-roll dentro del proyecto");
        t.stop();
        t.stop();
        t.record();
        assert!(t.in_count_in());
        assert_eq!(t.count_in_remaining_beats(), 4.0);
        assert!(!t.recording_active(), "en count-in no se graba");
        t.advance(2.0); // 4 beats a 120 BPM: cruza el inicio
        assert_eq!(t.position_beats(), 0.0);
        assert!(t.recording_active());
        t.punch_region = LoopRegion::new(4.0, 8.0);
        assert!(!t.recording_active(), "fuera del punch no se graba");
        t.seek_by(4.0);
        assert!(t.recording_active());
        t.seek_by(99.0);
        assert!(!t.recording_active(), "pasado el punch-out");
        t.seek_by(-999.0);
        assert_eq!(t.position_beats(), 0.0, "seek no baja de 0");
    }

    #[test]
    fn advance_wraps_in_loop() {
        let mut t = Transport::new(Tempo::new(120.0));
        t.loop_region = LoopRegion::new(0.0, 4.0);
        t.set_position_beats(3.0);
        t.play();
        let wraps = t.advance(1.0); // +2 beats: 3 -> 5 -> envuelve a 1
        assert_eq!(wraps, 1);
        assert!((t.position_beats() - 1.0).abs() < 1e-9);
    }
}
