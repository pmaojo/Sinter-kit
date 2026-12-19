//! Gestión polifónica de voces con estados, choke groups y atenuación anti-clic.
//!
//! Cada nota dispara una voz
//! que transiciona entre estados (Idle → Active → Releasing → Idle) y puede ser
//! forzosamente silenciada (Choked) por otra voz del mismo grupo de exclusión mutua
//! con una rampa exponencial sin chasquidos digitales ni discontinuidades.

/// Estados posibles de una voz en el motor de síntesis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceState {
    /// La voz está inactiva y disponible para asignación inmediata.
    Idle,
    /// La voz está sonando activamente (fases Attack/Decay/Sustain del envelope).
    Active,
    /// La voz ha recibido un NoteOff y está en fase de Release.
    Releasing,
    /// La voz ha sido silenciada forzosamente por un Choke Group o robo de voz.
    /// Contiene el número de muestras restantes en la rampa de atenuación.
    Choked {
        /// Muestras restantes en la rampa de atenuación.
        fade_samples_remaining: u32,
    },
}

/// Representación de una voz individual dentro del motor de síntesis.
#[derive(Debug, Clone)]
pub struct Voice {
    /// Estado actual de la voz.
    pub state: VoiceState,
    /// Índice del pad/nota MIDI que disparó esta voz (0..127).
    pub note: u8,
    /// Velocidad de impacto normalizada (0.0..1.0).
    pub velocity: f32,
    /// Posición de lectura actual en el sample (en muestras) o fase del oscilador.
    pub playback_position: f64,
    /// Grupo de exclusión mutua (Choke Group). `0` = sin grupo asignado.
    pub choke_group: u8,
    /// Ganancia actual de la rampa de atenuación (1.0 = volumen completo, 0.0 = silencio).
    pub fade_gain: f32,
    /// Factor de multiplicación exponencial aplicado por muestra en estado `Choked`.
    pub fade_step: f32,
    /// Número de serie secuencial asignado en el disparo para resolver el robo de voz más antigua.
    pub start_serial: u64,
    /// Índice de capa (0..3) que disparó esta voz. Motores multi-capa (ej. `Sinter Kit-drum-sampler`
    /// con capas Sample/Osc) lo fijan tras `allocate()` para saber qué capa renderizar en
    /// `process_block`; motores mono-capa lo ignoran (queda en 0).
    pub layer_idx: u8,
}

impl Voice {
    /// Crea una nueva voz en estado `Idle`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: VoiceState::Idle,
            note: 0,
            velocity: 0.0,
            playback_position: 0.0,
            choke_group: 0,
            fade_gain: 1.0,
            fade_step: 1.0,
            start_serial: 0,
            layer_idx: 0,
        }
    }

    /// Activa esta voz con los parámetros de disparo especificados.
    #[inline]
    pub const fn trigger(&mut self, note: u8, velocity: f32, choke_group: u8, serial: u64) {
        self.state = VoiceState::Active;
        self.note = note;
        self.velocity = if velocity.is_nan() || velocity < 0.0 {
            0.0
        } else if velocity > 1.0 {
            1.0
        } else {
            velocity
        };
        self.playback_position = 0.0;
        self.choke_group = choke_group;
        self.fade_gain = 1.0;
        self.fade_step = 1.0;
        self.start_serial = serial;
        self.layer_idx = 0;
    }

    /// Inicia la fase de release de la voz.
    #[inline]
    pub fn release(&mut self) {
        if self.state == VoiceState::Active {
            self.state = VoiceState::Releasing;
        }
    }

    /// Fuerza el silenciamiento de la voz con rampa exponencial anti-clic.
    #[inline]
    pub fn choke(&mut self, fade_duration_samples: u32) {
        let duration = fade_duration_samples.max(1);
        match self.state {
            VoiceState::Idle => {}
            VoiceState::Choked {
                ref mut fade_samples_remaining,
            } => {
                // Protección contra re-choke: mantener la menor duración sin reiniciar la ganancia
                *fade_samples_remaining = (*fade_samples_remaining).min(duration);
            }
            VoiceState::Active | VoiceState::Releasing => {
                // Coeficiente exacto: atenúa a -60 dB (0.001) al agotarse los samples
                self.fade_step = crate::math::powf(0.001_f32, 1.0 / duration as f32);
                self.state = VoiceState::Choked {
                    fade_samples_remaining: duration,
                };
            }
        }
    }

    /// Reinicia la voz inmediatamente al estado `Idle`.
    #[inline]
    pub const fn kill(&mut self) {
        self.state = VoiceState::Idle;
        self.fade_gain = 1.0;
        self.fade_step = 1.0;
        self.playback_position = 0.0;
    }

    /// Devuelve `true` si la voz puede ser reutilizada inmediatamente.
    #[inline]
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.state == VoiceState::Idle
    }

    /// Devuelve `true` si la voz está produciendo señal (activa, releasing o choked).
    #[inline]
    #[must_use]
    pub fn is_sounding(&self) -> bool {
        !self.is_idle()
    }

    /// Devuelve `true` si la voz se encuentra en estado de silenciamiento rápido (`Choked`).
    #[inline]
    #[must_use]
    pub const fn is_choked(&self) -> bool {
        matches!(self.state, VoiceState::Choked { .. })
    }

    /// Procesa un paso de la rampa de atenuación para voces en estado `Choked`.
    ///
    /// Devuelve la ganancia actual de fade y transiciona a `Idle` al finalizar la rampa.
    #[inline]
    pub fn process_choke_fade(&mut self) -> f32 {
        if let VoiceState::Choked {
            ref mut fade_samples_remaining,
        } = self.state
        {
            if *fade_samples_remaining == 0 {
                self.kill();
                return 0.0;
            }
            self.fade_gain *= self.fade_step;
            *fade_samples_remaining -= 1;
            if *fade_samples_remaining == 0 {
                self.kill();
                return 0.0;
            }
            self.fade_gain
        } else {
            self.fade_gain
        }
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "std")]
mod manager;

#[cfg(feature = "std")]
pub use manager::VoiceManager;

#[cfg(test)]
mod tests;
