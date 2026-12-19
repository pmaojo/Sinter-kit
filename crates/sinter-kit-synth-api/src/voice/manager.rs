use super::{Voice, VoiceState};

/// Gestor de polifonía que administra un pool fijo de voces preasignadas.
#[derive(Debug)]
pub struct VoiceManager {
    /// Pool fijo de voces preasignadas.
    voices: Vec<Voice>,
    /// Número máximo de voces simultáneas (garantizado >= 1).
    max_polyphony: usize,
    /// Duración por defecto de la rampa de atenuación en muestras.
    fade_duration_samples: u32,
    /// Contador monótono de disparo para ordenamiento estricto de robo de voz más antigua.
    clock_serial: u64,
}

#[cfg(feature = "std")]
impl VoiceManager {
    /// Crea un nuevo gestor con el número especificado de voces preasignadas.
    /// Si `max_polyphony == 0`, se ajusta automáticamente a 1 para evitar estados degenerados.
    #[must_use]
    pub fn new(max_polyphony: usize) -> Self {
        let count = max_polyphony.max(1);
        let voices = (0..count).map(|_| Voice::new()).collect();
        Self {
            voices,
            max_polyphony: count,
            fade_duration_samples: 88, // ~2.0 ms a 44.1 kHz
            clock_serial: 1,
        }
    }

    /// Establece la duración de la rampa de choke en muestras.
    #[inline]
    pub fn set_fade_duration_samples(&mut self, samples: u32) {
        self.fade_duration_samples = samples.max(1);
    }

    /// Configura la duración de la rampa de choke a partir de la frecuencia de muestreo y milisegundos.
    #[inline]
    pub fn set_fade_from_sample_rate(&mut self, sample_rate: f32, duration_ms: f32) {
        let samples = ((sample_rate * duration_ms) / 1000.0) as u32;
        self.set_fade_duration_samples(samples);
    }

    /// Busca una voz libre y la activa con los parámetros dados.
    ///
    /// # Estrategia de Asignación y Robo
    /// 1. Aplica Choke Group a todas las voces activas del mismo grupo (`choke_group > 0`).
    /// 2. Asigna la primera voz libre en estado `Idle`.
    /// 3. Si no hay libres, roba la voz **más antigua** en estado `Releasing`.
    /// 4. Si no hay en releasing, roba la voz **más antigua** en estado `Active`.
    /// 5. Como último recurso, roba la voz más antigua sonando aplicando fade suave.
    #[inline]
    pub fn allocate(&mut self, note: u8, velocity: f32, choke_group: u8) -> Option<usize> {
        let fade_samples = self.fade_duration_samples;

        // 1. Aplicar Choke Group
        if choke_group > 0 {
            for voice in self.voices.iter_mut() {
                if voice.is_sounding() && voice.choke_group == choke_group {
                    voice.choke(fade_samples);
                }
            }
        }

        let serial = self.clock_serial;
        self.clock_serial = self.clock_serial.wrapping_add(1);

        // 2. Buscar voz Idle
        if let Some(idx) = self.voices.iter().position(|v| v.is_idle()) {
            self.voices[idx].trigger(note, velocity, choke_group, serial);
            return Some(idx);
        }

        // 3. Robar la voz más antigua en Releasing
        let mut oldest_releasing = None;
        let mut min_rel_serial = u64::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            if v.state == VoiceState::Releasing && v.start_serial < min_rel_serial {
                min_rel_serial = v.start_serial;
                oldest_releasing = Some(i);
            }
        }
        if let Some(idx) = oldest_releasing {
            self.voices[idx].trigger(note, velocity, choke_group, serial);
            return Some(idx);
        }

        // 4. Robar la voz más antigua en Active
        let mut oldest_active = None;
        let mut min_act_serial = u64::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            if v.state == VoiceState::Active && v.start_serial < min_act_serial {
                min_act_serial = v.start_serial;
                oldest_active = Some(i);
            }
        }
        if let Some(idx) = oldest_active {
            self.voices[idx].trigger(note, velocity, choke_group, serial);
            return Some(idx);
        }

        // 5. Robar la voz más antigua de todo el pool
        let mut oldest_any = 0;
        let mut min_any_serial = u64::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            if v.start_serial < min_any_serial {
                min_any_serial = v.start_serial;
                oldest_any = i;
            }
        }
        self.voices[oldest_any].trigger(note, velocity, choke_group, serial);
        Some(oldest_any)
    }

    /// Libera la voz activa más antigua de la nota especificada.
    ///
    /// Un `note_off` no lleva identidad de disparo en MIDI: si la misma tecla se
    /// redisparó antes de que llegara el `note_off` viejo, liberar todas las voces
    /// de esa nota cortaría también el disparo nuevo. La correspondencia por orden
    /// (el `note_off` más viejo libera el disparo más viejo) es la guarda de
    /// generación aplicable sin cambiar el protocolo de eventos.
    ///
    /// Devuelve el índice de la voz liberada. El motor que guarda estado propio por
    /// voz debe soltar **solo** ese índice: soltar todas las de la nota anula la guarda.
    /// `None` significa que no quedaba ningún disparo activo de la nota.
    #[inline]
    pub fn release_note(&mut self, note: u8) -> Option<usize> {
        let oldest = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, v)| v.note == note && v.state == VoiceState::Active)
            .min_by_key(|(_, v)| v.start_serial)
            .map(|(i, _)| i);
        if let Some(i) = oldest {
            self.voices[i].release();
        }
        oldest
    }

    /// Libera solo el disparo identificado por `serial` (generación), si sigue activo.
    /// Un `note_off` de una generación anterior no toca disparos posteriores de la
    /// misma nota.
    #[inline]
    pub fn release_note_generation(&mut self, note: u8, serial: u64) {
        for voice in self.voices.iter_mut() {
            if voice.note == note
                && voice.state == VoiceState::Active
                && voice.start_serial == serial
            {
                voice.release();
            }
        }
    }

    /// Pone en release todas las voces activas.
    #[inline]
    pub fn release_all(&mut self) {
        for voice in self.voices.iter_mut() {
            if voice.state == VoiceState::Active {
                voice.release();
            }
        }
    }

    /// Silencia todas las voces inmediatamente (*panic stop*).
    #[inline]
    pub fn kill_all(&mut self) {
        for voice in self.voices.iter_mut() {
            voice.kill();
        }
    }

    /// Devuelve el índice de la primera voz que está sonando la nota dada, si existe.
    #[inline]
    #[must_use]
    pub fn voice_for_note(&self, note: u8) -> Option<usize> {
        self.voices
            .iter()
            .position(|v| v.is_sounding() && v.note == note)
    }

    /// Devuelve una referencia inmutable al pool de voces.
    #[inline]
    #[must_use]
    pub fn voices(&self) -> &[Voice] {
        &self.voices
    }

    /// Devuelve una referencia mutable al pool de voces para procesamiento DSP.
    #[inline]
    pub fn voices_mut(&mut self) -> &mut [Voice] {
        &mut self.voices
    }

    /// Devuelve el número de voces actualmente sonando.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.voices.iter().filter(|v| v.is_sounding()).count()
    }

    /// Devuelve la polifonía máxima configurada.
    #[inline]
    #[must_use]
    pub const fn max_polyphony(&self) -> usize {
        self.max_polyphony
    }
}
