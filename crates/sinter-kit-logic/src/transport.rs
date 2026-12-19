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
    /// Graba: desde parado arranca; reproduciendo, entra en grabación.
    pub fn record(&mut self) {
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
