//! Oscilador PolyBLEP y voz sustractiva (oscilador → ladder → VCA),
//! con drift analógico opcional y parámetros suavizados.

use super::common::{Drift, Smooth};
use super::Vca;
use crate::{poly_blep, ZdfLadder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Saw,
    Square,
    Triangle,
}

/// Oscilador con PolyBLEP en sierra/cuadrada.
///
/// `freq` y `pulse_width` se suavizan (3/10 ms) para que moverlos no
/// produzca zipper; [`Oscillator::snap_params`] salta sin rampa.
/// `drift_amount` 0 = afinación exacta; 1 = tolerancia analógica completa.
#[derive(Debug, Clone)]
pub struct Oscillator {
    pub wave: Wave,
    phase: f32,
    pub freq: f32,
    pub pulse_width: f32,
    pub drift_amount: f32,
    drift: Drift,
    smooth_freq: Smooth,
    smooth_pw: Smooth,
}
impl Oscillator {
    #[must_use]
    pub fn new(wave: Wave) -> Self {
        Self {
            wave,
            phase: 0.0,
            freq: 440.0,
            pulse_width: 0.5,
            drift_amount: 0.0,
            drift: Drift::new(),
            smooth_freq: Smooth::new(440.0, 3.0),
            smooth_pw: Smooth::new(0.5, 10.0),
        }
    }
    pub fn reset(&mut self) {
        self.phase = 0.0;
        self.snap_params();
    }
    /// Identidad de voz para el drift determinista (tolerancias por voz).
    pub fn set_voice_id(&mut self, voice_id: usize) {
        self.drift.set_voice_id(voice_id);
    }
    /// Snap de parámetros sin rampa (preset/reset/note_on).
    pub fn snap_params(&mut self) {
        self.smooth_freq.snap(self.freq);
        self.smooth_pw.snap(self.pulse_width);
    }
    pub fn process(&mut self, sample_rate: f32) -> f32 {
        self.drift.amount = self.drift_amount;
        let (pitch_mult, _) = self.drift.next(sample_rate);
        let freq = self.smooth_freq.tick(self.freq, sample_rate) * pitch_mult;
        let dt = (freq / sample_rate).clamp(0.0, 0.49);
        let p = self.phase;
        let mut out = match self.wave {
            Wave::Sine => libm::sinf(2.0 * core::f32::consts::PI * p),
            Wave::Saw => 2.0 * p - 1.0 - poly_blep(p, dt),
            Wave::Square => {
                let pw = self
                    .smooth_pw
                    .tick(self.pulse_width, sample_rate)
                    .clamp(0.05, 0.95);
                let mut v = if p < pw { 1.0 } else { -1.0 };
                v += poly_blep(p, dt);
                v -= poly_blep((p - pw).rem_euclid(1.0), dt);
                v
            }
            Wave::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
        };
        if !out.is_finite() {
            out = 0.0;
        }
        self.phase = (p + dt).rem_euclid(1.0);
        out
    }
}

/// Voz de sinte lista para componer: oscilador → ladder → VCA.
///
/// Cutoff suavizado en dominio log2 (10 ms) y resonancia lineal; el drift
/// mueve tono (vía oscilador) y cutoff con la misma identidad de voz.
#[derive(Debug, Clone)]
pub struct SynthVoice {
    pub osc: Oscillator,
    pub filter: ZdfLadder,
    pub vca: Vca,
    pub cutoff: f32,
    pub resonance: f32,
    pub drift_amount: f32,
    drift: Drift,
    smooth_cutoff_log: Smooth,
    smooth_resonance: Smooth,
}
impl SynthVoice {
    #[must_use]
    pub fn new(wave: Wave) -> Self {
        Self {
            osc: Oscillator::new(wave),
            filter: ZdfLadder::new(),
            vca: Vca::new(),
            cutoff: 2_000.0,
            resonance: 0.3,
            drift_amount: 0.0,
            drift: Drift::new(),
            smooth_cutoff_log: Smooth::new(libm::log2f(2_000.0), 10.0),
            smooth_resonance: Smooth::new(0.3, 10.0),
        }
    }
    /// Identidad de voz para el drift determinista.
    pub fn set_voice_id(&mut self, voice_id: usize) {
        self.osc.set_voice_id(voice_id);
        self.drift.set_voice_id(voice_id);
    }
    /// Snap de parámetros sin rampa (preset/reset/note_on).
    pub fn snap_params(&mut self) {
        self.osc.snap_params();
        self.smooth_cutoff_log
            .snap(libm::log2f(self.cutoff.max(1.0)));
        self.smooth_resonance.snap(self.resonance);
    }
    pub fn process(&mut self, sample_rate: f32) -> f32 {
        self.osc.drift_amount = self.drift_amount;
        self.drift.amount = self.drift_amount;
        let (_, cutoff_mult) = self.drift.next(sample_rate);
        let cutoff = libm::exp2f(
            self.smooth_cutoff_log
                .tick(libm::log2f(self.cutoff.max(1.0)), sample_rate),
        ) * cutoff_mult;
        let resonance = self.smooth_resonance.tick(self.resonance, sample_rate);
        let raw = self.osc.process(sample_rate);
        let filtered = self
            .filter
            .process_lp24(raw, cutoff, resonance, sample_rate);
        self.vca.process(filtered)
    }
}
