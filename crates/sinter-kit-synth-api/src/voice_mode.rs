//! Modos de voz comunes a los sintetizadores: polifonía/mono/legato/unísono, portamento y
//! reparto de unísono (detune y panorama). Todo el estado es de tamaño fijo: se puede llamar
//! desde `process_block` sin bloquear, alocar ni hacer panic.

/// Cómo se reparten las notas entre las voces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoiceMode {
    /// Una voz por nota.
    #[default]
    Poly,
    /// Una sola voz con prioridad a la última nota; cada nota nueva redispara las envolventes.
    Mono,
    /// Como `Mono`, pero una nota ligada a otra que aún suena NO redispara las envolventes.
    Legato,
    /// Varias voces detunadas por nota (ver [`UnisonSpread`]).
    Unison,
}

impl VoiceMode {
    /// Convierte el valor de un parámetro (0 = Poly, 1 = Mono, 2 = Legato, 3 = Unison).
    #[must_use]
    pub const fn from_param(value: f32) -> Self {
        match (value.clamp(0.0, 3.0) + 0.5) as u8 {
            1 => Self::Mono,
            2 => Self::Legato,
            3 => Self::Unison,
            _ => Self::Poly,
        }
    }

    /// Inverso de [`VoiceMode::from_param`].
    #[must_use]
    pub const fn to_param(self) -> f32 {
        match self {
            Self::Poly => 0.0,
            Self::Mono => 1.0,
            Self::Legato => 2.0,
            Self::Unison => 3.0,
        }
    }

    /// `true` si el modo usa una sola voz con pila de notas.
    #[must_use]
    pub const fn is_monophonic(self) -> bool {
        matches!(self, Self::Mono | Self::Legato)
    }
}

/// Cuándo se aplica el deslizamiento entre notas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PortamentoMode {
    /// Sin deslizamiento.
    #[default]
    Off,
    /// Desliza siempre desde la última nota.
    Always,
    /// Desliza solo si la nota nueva llega con otra aún pulsada.
    Legato,
}

impl PortamentoMode {
    /// Convierte el valor de un parámetro (0 = Off, 1 = Always, 2 = Legato).
    #[must_use]
    pub const fn from_param(value: f32) -> Self {
        match (value.clamp(0.0, 2.0) + 0.5) as u8 {
            1 => Self::Always,
            2 => Self::Legato,
            _ => Self::Off,
        }
    }

    /// Inverso de [`PortamentoMode::from_param`].
    #[must_use]
    pub const fn to_param(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Always => 1.0,
            Self::Legato => 2.0,
        }
    }
}

/// Deslizamiento de tono a tiempo constante (el mismo tiempo para cualquier intervalo), en
/// semitonos. `advance()` devuelve el tono actual por muestra, lineal en semitonos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portamento {
    /// Modo de aplicación.
    pub mode: PortamentoMode,
    /// Tiempo del deslizamiento en segundos.
    pub time_s: f32,
    current: f32,
    target: f32,
    step: f32,
    remaining: u32,
    started: bool,
}

impl Default for Portamento {
    fn default() -> Self {
        Self::new()
    }
}

impl Portamento {
    /// Portamento apagado y sin nota.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            mode: PortamentoMode::Off,
            time_s: 0.0,
            current: 0.0,
            target: 0.0,
            step: 0.0,
            remaining: 0,
            started: false,
        }
    }

    /// Fija el tono (en semitonos/nota MIDI) de una nota nueva. `held` indica si había otra
    /// nota pulsada; decide si se desliza o se salta, según el modo y el tiempo.
    pub fn set_target(&mut self, semitones: f32, held: bool, sample_rate: f32) {
        let glide = match self.mode {
            PortamentoMode::Off => false,
            PortamentoMode::Always => true,
            PortamentoMode::Legato => held,
        };
        let samples = (self.time_s.max(0.0) * sample_rate.max(1.0)) as u32;
        self.target = semitones;
        let was_started = core::mem::replace(&mut self.started, true);
        if glide && was_started && samples > 0 && (semitones - self.current).abs() > f32::EPSILON {
            self.remaining = samples;
            self.step = (semitones - self.current) / samples as f32;
        } else {
            self.current = semitones;
            self.remaining = 0;
            self.step = 0.0;
        }
    }

    /// Tono actual sin avanzar.
    #[must_use]
    pub const fn current(&self) -> f32 {
        self.current
    }

    /// `true` mientras el deslizamiento no ha llegado al destino.
    #[must_use]
    pub const fn is_gliding(&self) -> bool {
        self.remaining > 0
    }

    /// Avanza una muestra y devuelve el tono en semitonos.
    #[inline]
    pub fn advance(&mut self) -> f32 {
        if self.remaining > 0 {
            self.remaining -= 1;
            self.current = if self.remaining == 0 {
                self.target
            } else {
                self.current + self.step
            };
        }
        self.current
    }
}

/// Máximo de voces de unísono por nota.
mod note_stack;
mod unison;

pub use note_stack::{retriggers, GroupRelease, NoteStack};
pub use unison::{UnisonSpread, MAX_UNISON_VOICES};

#[cfg(test)]
mod tests;
