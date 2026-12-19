//! LFO libre reutilizable (vibrato, trémolo, modulación de filtro/wavetable...).

use core::f32::consts::TAU;

/// Forma de onda de un [`Lfo`] libre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LfoWaveform {
    /// Onda sinusoidal.
    Sine,
    /// Onda triangular.
    Triangle,
    /// Diente de sierra ascendente.
    Sawtooth,
    /// Onda cuadrada.
    Square,
}

/// Oscilador de baja frecuencia de fase libre (no sincronizado a ninguna voz).
///
/// La salida de [`Lfo::process`] es bipolar en el rango `[-1.0, 1.0]`; usa
/// [`Lfo::process_unipolar`] cuando el destino de modulación requiere `[0.0, 1.0]`
/// (ej. trémolo de amplitud).
///
/// Real-time-safe: `process` no asigna memoria ni bloquea.
#[derive(Debug, Clone, Copy)]
pub struct Lfo {
    /// Forma de onda generada.
    pub waveform: LfoWaveform,
    /// Frecuencia de oscilación en Hz.
    pub rate_hz: f32,
    phase: f32,
}

impl Lfo {
    /// Crea un LFO con la forma de onda y frecuencia dadas, en fase `0.0`.
    #[must_use]
    pub const fn new(waveform: LfoWaveform, rate_hz: f32) -> Self {
        Self {
            waveform,
            rate_hz,
            phase: 0.0,
        }
    }

    /// Reinicia la fase a `0.0`, útil para un modo "retrigger" en el `note_on`.
    #[inline]
    pub const fn reset_phase(&mut self) {
        self.phase = 0.0;
    }

    /// Fase actual normalizada (0.0..1.0).
    #[inline]
    #[must_use]
    pub const fn phase(&self) -> f32 {
        self.phase
    }

    /// Avanza la fase `dt` segundos y devuelve la salida bipolar `[-1.0, 1.0]`.
    pub fn process(&mut self, dt: f32) -> f32 {
        self.phase += self.rate_hz * dt;
        if !(0.0..1.0).contains(&self.phase) {
            self.phase -= crate::math::floorf(self.phase);
        }

        match self.waveform {
            LfoWaveform::Sine => crate::math::sinf(self.phase * TAU),
            LfoWaveform::Triangle => {
                if self.phase < 0.5 {
                    4.0 * self.phase - 1.0
                } else {
                    3.0 - 4.0 * self.phase
                }
            }
            LfoWaveform::Sawtooth => 2.0 * self.phase - 1.0,
            LfoWaveform::Square => {
                if self.phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
        }
    }

    /// Avanza la fase `dt` segundos y devuelve la salida unipolar `[0.0, 1.0]`.
    #[inline]
    pub fn process_unipolar(&mut self, dt: f32) -> f32 {
        (self.process(dt) + 1.0) * 0.5
    }
}

impl Default for Lfo {
    fn default() -> Self {
        Self::new(LfoWaveform::Sine, 5.0)
    }
}

/// Formas de onda del [`PolyLfo`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedLfoWaveform {
    /// Onda sinusoidal.
    Sine,
    /// Onda triangular.
    Triangle,
    /// Diente de sierra ascendente.
    SawUp,
    /// Diente de sierra descendente.
    SawDown,
    /// Onda cuadrada.
    Square,
    /// Sample & Hold: un valor aleatorio constante por ciclo.
    SampleAndHold,
    /// Aleatorio suavizado: S&H filtrado por un polo (deriva orgánica).
    SmoothRandom,
}

impl ExtendedLfoWaveform {
    /// Forma de onda por índice de selector (`0..=6`, en el orden de declaración).
    #[must_use]
    pub const fn from_index(idx: u8) -> Self {
        match idx {
            0 => Self::Sine,
            1 => Self::Triangle,
            2 => Self::SawUp,
            3 => Self::SawDown,
            4 => Self::Square,
            5 => Self::SampleAndHold,
            _ => Self::SmoothRandom,
        }
    }
}

/// Modo de reinicio de fase de un [`PolyLfo`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LfoTriggerMode {
    /// Fase libre: el note-on no la reinicia.
    FreeRun,
    /// La fase vuelve a 0 en cada note-on.
    KeyRetrigger,
    /// Un único ciclo tras el note-on y después silencio (pseudo-envolvente).
    OneShot,
}

/// LFO con estado por voz: retrigger, delay + fade-in y formas aleatorias (S&H).
///
/// Cada voz posee su propia instancia, de modo que los acordes conservan el batimiento
/// desacoplado entre notas. Real-time-safe: el azar usa un LCG inline, sin heap.
#[derive(Debug, Clone, Copy)]
pub struct PolyLfo {
    /// Forma de onda.
    pub waveform: ExtendedLfoWaveform,
    /// Modo de reinicio de fase.
    pub trigger_mode: LfoTriggerMode,
    /// Frecuencia en Hz.
    pub rate_hz: f32,
    /// Retardo en ms desde el note-on antes de que empiece a modular.
    pub delay_ms: f32,
    /// Rampa en ms de 0 a profundidad completa tras el retardo.
    pub fade_in_ms: f32,
    phase: f32,
    elapsed_s: f32,
    current_sh: f32,
    smooth_sh: f32,
    rng_seed: u32,
    finished: bool,
}

impl PolyLfo {
    /// Crea un LFO en fase 0, sin delay ni fade, con la semilla de azar dada.
    #[must_use]
    pub const fn new(waveform: ExtendedLfoWaveform, rate_hz: f32, seed: u32) -> Self {
        Self {
            waveform,
            trigger_mode: LfoTriggerMode::FreeRun,
            rate_hz,
            delay_ms: 0.0,
            fade_in_ms: 0.0,
            phase: 0.0,
            elapsed_s: 0.0,
            current_sh: 0.0,
            smooth_sh: 0.0,
            rng_seed: seed,
            finished: false,
        }
    }

    #[inline]
    fn next_random(&mut self) -> f32 {
        self.rng_seed = self
            .rng_seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.rng_seed >> 16) as f32 / 32_767.5 - 1.0
    }

    /// Notifica un note-on: reinicia delay/fade siempre y la fase según [`LfoTriggerMode`].
    pub fn note_on(&mut self) {
        self.elapsed_s = 0.0;
        self.finished = false;
        if self.trigger_mode != LfoTriggerMode::FreeRun {
            self.phase = 0.0;
        }
        // Sin este valor inicial, el primer ciclo de un S&H sonaría siempre a 0.
        self.current_sh = self.next_random();
        self.smooth_sh = self.current_sh;
    }

    /// `true` cuando un LFO `OneShot` ya completó su ciclo.
    #[inline]
    #[must_use]
    pub const fn is_finished(&self) -> bool {
        self.finished
    }

    /// Fase normalizada actual (0.0..1.0).
    #[inline]
    #[must_use]
    pub const fn phase(&self) -> f32 {
        self.phase
    }

    /// Avanza `dt` segundos y devuelve la salida bipolar `[-1, 1]` multiplicada por el fade.
    #[inline]
    pub fn process(&mut self, dt: f32) -> f32 {
        if self.finished {
            return 0.0;
        }
        self.elapsed_s += dt;
        let delay_s = self.delay_ms.max(0.0) * 0.001;
        let fade_s = self.fade_in_ms.max(0.0) * 0.001;
        let fade = if self.elapsed_s < delay_s {
            0.0
        } else if fade_s > 0.0 {
            ((self.elapsed_s - delay_s) / fade_s).min(1.0)
        } else {
            1.0
        };

        let raw = match self.waveform {
            ExtendedLfoWaveform::Sine => crate::math::sinf(self.phase * TAU),
            // Misma fase que `Lfo`: arranca en -1 y alcanza +1 a media vuelta.
            ExtendedLfoWaveform::Triangle => 1.0 - 4.0 * (self.phase - 0.5).abs(),
            ExtendedLfoWaveform::SawUp => 2.0 * self.phase - 1.0,
            ExtendedLfoWaveform::SawDown => 1.0 - 2.0 * self.phase,
            ExtendedLfoWaveform::Square => {
                if self.phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            ExtendedLfoWaveform::SampleAndHold => self.current_sh,
            ExtendedLfoWaveform::SmoothRandom => self.smooth_sh,
        };

        self.phase += self.rate_hz.max(0.0) * dt;
        if self.phase >= 1.0 {
            if self.trigger_mode == LfoTriggerMode::OneShot {
                self.finished = true;
                self.phase = 1.0 - f32::EPSILON;
            } else {
                self.phase -= crate::math::floorf(self.phase);
                self.current_sh = self.next_random();
            }
        }
        // Polo cuyo tiempo de asentamiento escala con el periodo (~1/4 de ciclo).
        let coeff = (self.rate_hz.max(0.0) * dt * 4.0).min(1.0);
        self.smooth_sh += coeff * (self.current_sh - self.smooth_sh);

        raw * fade
    }
}

impl Default for PolyLfo {
    fn default() -> Self {
        Self::new(ExtendedLfoWaveform::Sine, 5.0, 0x1234_5678)
    }
}

#[cfg(test)]
mod tests;
