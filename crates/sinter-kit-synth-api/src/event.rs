//! Eventos genéricos de motor.
//!
//! El contrato no conoce el roster de instrumentos de ningún producto: el
//! destino es un identificador opaco que asigna el host al registrar cada
//! motor, y el tipo de evento es vocabulario musical común. Es `Copy` y sin
//! asignaciones para poder viajar por una cola SPSC hacia el hilo de audio.

/// Destino opaco de un evento: lo asigna el host, el contrato no lo interpreta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EngineId(pub u32);

impl EngineId {
    /// Destino comodín para eventos de difusión que decide el host.
    pub const BROADCAST: Self = Self(u32::MAX);
}

/// Vocabulario genérico de eventos que un motor puede recibir en un bloque.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EngineEventKind {
    /// Nota activada (MIDI 0..=127) con velocidad normalizada 0.0..=1.0.
    NoteOn {
        /// Nota MIDI 0..=127.
        note: u8,
        /// Velocidad normalizada 0.0..=1.0.
        velocity: f32,
    },
    /// Nota liberada (MIDI 0..=127).
    NoteOff {
        /// Nota MIDI 0..=127.
        note: u8,
    },
    /// Control continuo estilo MIDI CC, valor normalizado 0.0..=1.0.
    ControlChange {
        /// Número de controlador 0..=127.
        controller: u8,
        /// Valor normalizado 0.0..=1.0.
        value: f32,
    },
    /// Pitch bend normalizado -1.0..=1.0.
    PitchBend {
        /// Valor normalizado -1.0..=1.0.
        value: f32,
    },
    /// Cambio de programa/preset por índice opaco del motor.
    ProgramChange {
        /// Índice opaco de programa.
        program: u16,
    },
    /// Cambio de parámetro por índice de `ParamDescriptor`, valor físico.
    ParamChange {
        /// Índice de parámetro.
        index: u16,
        /// Valor físico.
        value: f32,
    },
    /// Extensión del host: etiqueta y valor sin significado en el contrato.
    Custom {
        /// Etiqueta del host.
        tag: u32,
        /// Valor sin significado en el contrato.
        value: f32,
    },
}

/// Evento dirigido a un motor concreto.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineEvent {
    /// Motor destino, opaco para el contrato.
    pub target: EngineId,
    /// Qué ocurre.
    pub kind: EngineEventKind,
}

impl EngineEvent {
    /// Constructor de nota activada.
    #[must_use]
    pub const fn note_on(target: EngineId, note: u8, velocity: f32) -> Self {
        Self {
            target,
            kind: EngineEventKind::NoteOn { note, velocity },
        }
    }

    /// Constructor de nota liberada.
    #[must_use]
    pub const fn note_off(target: EngineId, note: u8) -> Self {
        Self {
            target,
            kind: EngineEventKind::NoteOff { note },
        }
    }

    /// La liberación correspondiente si es una activación de nota.
    #[must_use]
    pub const fn to_note_off(&self) -> Option<Self> {
        match self.kind {
            EngineEventKind::NoteOn { note, .. } => Some(Self::note_off(self.target, note)),
            _ => None,
        }
    }

    /// `true` si es activación de nota.
    #[must_use]
    pub const fn is_note_on(&self) -> bool {
        matches!(self.kind, EngineEventKind::NoteOn { .. })
    }

    /// `true` si es liberación de nota.
    #[must_use]
    pub const fn is_note_off(&self) -> bool {
        matches!(self.kind, EngineEventKind::NoteOff { .. })
    }

    /// `true` si es nota (activación o liberación).
    #[must_use]
    pub const fn is_note(&self) -> bool {
        matches!(
            self.kind,
            EngineEventKind::NoteOn { .. } | EngineEventKind::NoteOff { .. }
        )
    }

    /// Nota MIDI si el evento la lleva.
    #[must_use]
    pub const fn note(&self) -> Option<u8> {
        match self.kind {
            EngineEventKind::NoteOn { note, .. } | EngineEventKind::NoteOff { note } => Some(note),
            _ => None,
        }
    }

    /// Velocidad normalizada si el evento la lleva.
    #[must_use]
    pub const fn velocity(&self) -> Option<f32> {
        match self.kind {
            EngineEventKind::NoteOn { velocity, .. } => Some(velocity),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_is_opaque_and_round_trips() {
        let event = EngineEvent::note_on(EngineId(42), 60, 0.75);
        assert_eq!(event.target, EngineId(42));
        assert!(event.is_note_on());
        assert_eq!(event.note(), Some(60));
        assert_eq!(event.velocity(), Some(0.75));
    }

    #[test]
    fn note_off_has_no_velocity() {
        let event = EngineEvent::note_off(EngineId::BROADCAST, 60);
        assert!(event.is_note());
        assert!(!event.is_note_on());
        assert_eq!(event.velocity(), None);
    }

    #[test]
    fn custom_event_carries_no_note() {
        let event = EngineEvent {
            target: EngineId(1),
            kind: EngineEventKind::Custom { tag: 9, value: 0.5 },
        };
        assert_eq!(event.note(), None);
    }
}
