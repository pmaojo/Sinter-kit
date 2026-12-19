//! Piezas compartidas por las voces: suavizado de parámetros y drift.
//!
//! El suavizado reutiliza `ParamSmoother` de `sinter-kit-synth-api` (un polo,
//! anti-zipper) y el drift las tolerancias de `crate::drift`. Regla de la
//! casa: mover un mando suaviza; cargar preset o `note_on` hace snap sin
//! rampa (`snap_params`), para no arrastrar el valor anterior.

use crate::{slow_drift_cutoff_mult, slow_drift_pitch_mult, SlowDrift, VoiceDrift};
use sinter_kit_synth_api::ParamSmoother;

/// Suavizador con tiempo fijo que se retemporiza si cambia la tasa.
#[derive(Debug, Clone, Copy)]
pub(super) struct Smooth {
    inner: ParamSmoother,
    ms: f32,
    sample_rate: f32,
}

impl Smooth {
    pub(super) fn new(value: f32, ms: f32) -> Self {
        Self {
            inner: ParamSmoother::new(value),
            ms,
            sample_rate: 0.0,
        }
    }

    /// Avanza una muestra hacia `target` a la tasa dada.
    pub(super) fn tick(&mut self, target: f32, sample_rate: f32) -> f32 {
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            self.inner.set_time_ms(self.ms, sample_rate);
        }
        self.inner.set_target(target);
        self.inner.tick()
    }

    /// Salto inmediato (preset/reset/note_on).
    pub(super) fn snap(&mut self, value: f32) {
        self.inner.snap(value);
    }
}

/// Drift analógico por voz: tolerancia fija + vagabundeo lento.
///
/// `amount` 0 (defecto) = afinación digital exacta; 1 = tolerancias
/// completas de `VoiceDrift`/`SlowDrift`. El vagabundeo es libre: no se
/// reinicia en `note_on`, cada nota lo caza en un punto distinto.
#[derive(Debug, Clone, Copy)]
pub(super) struct Drift {
    pub(super) amount: f32,
    voice: VoiceDrift,
    slow: SlowDrift,
}

impl Drift {
    pub(super) fn new() -> Self {
        Self::from_voice_id(0)
    }

    pub(super) fn from_voice_id(voice_id: usize) -> Self {
        Self {
            amount: 0.0,
            voice: VoiceDrift::from_voice_id(voice_id),
            slow: SlowDrift::from_voice_id(voice_id),
        }
    }

    pub(super) fn set_voice_id(&mut self, voice_id: usize) {
        self.voice = VoiceDrift::from_voice_id(voice_id);
        self.slow = SlowDrift::from_voice_id(voice_id);
    }

    /// Avanza el vagabundeo una muestra y devuelve
    /// `(multiplicador de tono, multiplicador de cutoff)`.
    pub(super) fn next(&mut self, sample_rate: f32) -> (f32, f32) {
        let amount = self.amount.clamp(0.0, 1.0);
        let (pitch_off, cutoff_off) = self.slow.next(1.0 / sample_rate.max(1.0));
        let pitch = (1.0 + (self.voice.pitch_mult - 1.0) * amount)
            * slow_drift_pitch_mult(pitch_off, amount);
        let cutoff = (1.0 + (self.voice.cutoff_mult - 1.0) * amount)
            * slow_drift_cutoff_mult(cutoff_off, amount);
        (pitch, cutoff)
    }
}
