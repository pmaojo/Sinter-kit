//! Envolvente ADSR reutilizable por cualquier `SynthEngine`.
//!
//! Provee un generador de envolvente Attack/Decay/Sustain/Release con estado propio
//! por voz, con dos curvas de caída seleccionables: [`EnvelopeCurve::Linear`] (rampas
//! rectas, la más común en síntesis substractiva/FM clásica) y [`EnvelopeCurve::Analog`]
//! (acercamiento exponencial al objetivo, emulando la respuesta de un VCA analógico).

/// Etapa activa de una [`Envelope`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeStage {
    /// Envolvente en reposo, sin señal (`0.0`).
    Idle,
    /// Rampa de ataque hacia `1.0`.
    Attack,
    /// Meseta a `1.0` tras el Attack, antes de iniciar el Decay (`EnvelopeParams::hold_ms`).
    /// Se omite por completo cuando `hold_ms <= 0.0`, el valor por defecto.
    Hold,
    /// Caída desde `1.0` hacia el nivel de sustain.
    Decay,
    /// Nivel de sustain mantenido mientras la nota permanece pulsada.
    Sustain,
    /// Caída desde el valor actual hacia `0.0` tras el `note_off`.
    Release,
}

/// Forma de la curva de caída (`Decay`/`Release`) de una envolvente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeCurve {
    /// Rampas lineales en amplitud.
    Linear,
    /// Acercamiento exponencial al valor objetivo, emulando circuitería analógica.
    Analog,
}

/// Parámetros de tiempo y nivel de una envolvente ADSR, en milisegundos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvelopeParams {
    /// Duración de la rampa de ataque en milisegundos.
    pub attack_ms: f32,
    /// Duración de la meseta a nivel máximo tras el Attack, antes de iniciar el Decay,
    /// en milisegundos. `0.0` (el valor por defecto y el de [`EnvelopeParams::new`])
    /// omite esta etapa por completo, igual que una ADSR clásica sin Hold.
    pub hold_ms: f32,
    /// Duración de la caída hasta el nivel de sustain en milisegundos.
    pub decay_ms: f32,
    /// Nivel de sustain mantenido (0.0..1.0).
    pub sustain_level: f32,
    /// Duración de la caída final tras el `note_off`, en milisegundos.
    pub release_ms: f32,
    /// Curva de caída aplicada en las fases Decay y Release.
    pub curve: EnvelopeCurve,
}

impl Default for EnvelopeParams {
    fn default() -> Self {
        Self {
            attack_ms: 10.0,
            hold_ms: 0.0,
            decay_ms: 300.0,
            sustain_level: 0.7,
            release_ms: 400.0,
            curve: EnvelopeCurve::Linear,
        }
    }
}

impl EnvelopeParams {
    /// Crea parámetros ADSR con curva [`EnvelopeCurve::Linear`] y sin etapa Hold
    /// (`hold_ms = 0.0`); usa [`Self::with_hold`] para añadirla.
    #[must_use]
    pub const fn new(attack_ms: f32, decay_ms: f32, sustain_level: f32, release_ms: f32) -> Self {
        Self {
            attack_ms,
            hold_ms: 0.0,
            decay_ms,
            sustain_level,
            release_ms,
            curve: EnvelopeCurve::Linear,
        }
    }

    /// Devuelve una copia de estos parámetros con la curva de caída especificada.
    #[must_use]
    pub const fn with_curve(mut self, curve: EnvelopeCurve) -> Self {
        self.curve = curve;
        self
    }

    /// Devuelve una copia de estos parámetros con una etapa Hold de `hold_ms`
    /// milisegundos insertada entre el Attack y el Decay (AHDSR en vez de ADSR).
    #[must_use]
    pub const fn with_hold(mut self, hold_ms: f32) -> Self {
        self.hold_ms = hold_ms;
        self
    }
}

/// Generador de envolvente ADSR con estado propio por voz.
///
/// Real-time-safe: [`Envelope::process`] no asigna memoria ni bloquea.
#[derive(Debug, Clone, Copy)]
pub struct Envelope {
    stage: EnvelopeStage,
    value: f32,
    /// Tiempo transcurrido en la etapa Hold, en segundos. Solo se usa mientras
    /// `stage == Hold`; se reinicia en cada `trigger()`.
    hold_elapsed_s: f32,
}

impl Envelope {
    /// Crea una envolvente nueva en estado `Idle`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            stage: EnvelopeStage::Idle,
            value: 0.0,
            hold_elapsed_s: 0.0,
        }
    }

    /// Dispara la envolvente, iniciando la fase de Attack desde el valor actual.
    #[inline]
    pub const fn trigger(&mut self) {
        self.stage = EnvelopeStage::Attack;
        self.hold_elapsed_s = 0.0;
    }

    /// Inicia la fase de Release. No tiene efecto si la envolvente está `Idle`.
    #[inline]
    pub fn release(&mut self) {
        if self.stage != EnvelopeStage::Idle {
            self.stage = EnvelopeStage::Release;
        }
    }

    /// Silencia la envolvente inmediatamente, volviendo a `Idle` con valor `0.0`.
    #[inline]
    pub const fn kill(&mut self) {
        self.stage = EnvelopeStage::Idle;
        self.value = 0.0;
        self.hold_elapsed_s = 0.0;
    }

    /// Devuelve `true` si la envolvente está en reposo (`Idle`).
    #[inline]
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.stage == EnvelopeStage::Idle
    }

    /// Devuelve la etapa activa de la envolvente.
    #[inline]
    #[must_use]
    pub const fn stage(&self) -> EnvelopeStage {
        self.stage
    }

    /// Avanza la envolvente `dt` segundos y devuelve el nivel resultante (0.0..1.0).
    pub fn process(&mut self, params: &EnvelopeParams, dt: f32) -> f32 {
        match self.stage {
            EnvelopeStage::Idle => {
                self.value = 0.0;
            }
            EnvelopeStage::Attack => {
                let rate = 1.0 / (params.attack_ms * 0.001).max(0.001);
                self.value += rate * dt;
                if self.value >= 1.0 {
                    self.value = 1.0;
                    self.stage = if params.hold_ms > 0.0 {
                        self.hold_elapsed_s = 0.0;
                        EnvelopeStage::Hold
                    } else {
                        EnvelopeStage::Decay
                    };
                }
            }
            EnvelopeStage::Hold => {
                self.value = 1.0;
                self.hold_elapsed_s += dt;
                if self.hold_elapsed_s >= params.hold_ms * 0.001 {
                    self.stage = EnvelopeStage::Decay;
                }
            }
            EnvelopeStage::Decay => match params.curve {
                EnvelopeCurve::Linear => {
                    let rate = (1.0 - params.sustain_level) / (params.decay_ms * 0.001).max(0.001);
                    self.value -= rate * dt;
                    if self.value <= params.sustain_level {
                        self.value = params.sustain_level;
                        self.stage = EnvelopeStage::Sustain;
                    }
                }
                EnvelopeCurve::Analog => {
                    let rate = 1.0 / (params.decay_ms.max(1.0) * 0.001);
                    let target = params.sustain_level.clamp(0.0, 1.0);
                    self.value -= rate * dt * (self.value - target + 0.05);
                    if self.value <= target {
                        self.value = target;
                        self.stage = EnvelopeStage::Sustain;
                    }
                }
            },
            EnvelopeStage::Sustain => {
                self.value = params.sustain_level;
            }
            EnvelopeStage::Release => match params.curve {
                EnvelopeCurve::Linear => {
                    let rate =
                        params.sustain_level.max(0.1) / (params.release_ms * 0.001).max(0.001);
                    self.value -= rate * dt;
                    if self.value <= 0.0001 {
                        self.value = 0.0;
                        self.stage = EnvelopeStage::Idle;
                    }
                }
                EnvelopeCurve::Analog => {
                    let rate = 1.0 / (params.release_ms.max(1.0) * 0.001);
                    self.value -= rate * dt * (self.value + 0.02);
                    if self.value <= 0.001 {
                        self.value = 0.0;
                        self.stage = EnvelopeStage::Idle;
                    }
                }
            },
        }
        self.value
    }
}

impl Default for Envelope {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
