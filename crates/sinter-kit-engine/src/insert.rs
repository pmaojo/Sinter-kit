//! Cadena de insertos de audio RT-safe: efectos estéreo en serie con bypass
//! y reporte de latencia total para compensación PDC.

/// Contrato de efecto estéreo en tiempo real para insertos de pista/bus/master.
///
/// `process` corre en el hilo de audio: sin asignaciones, bloqueos ni E/S.
pub trait AudioEffect: Send {
    /// Nombre legible del efecto.
    fn name(&self) -> &str;

    /// Prepara el efecto para `sample_rate` y `max_block_size` (aquí sí se preasigna).
    fn prepare(&mut self, _sample_rate: f32, _max_block_size: usize) {}

    /// Procesa `left`/`right` en su sitio sin asignar memoria.
    fn process(&mut self, left: &mut [f32], right: &mut [f32], sample_rate: f32);

    /// Muestras de retardo introducidas (p. ej. look-ahead o oversampling).
    fn latency_samples(&self) -> usize {
        0
    }

    /// Limpia colas y estado interno.
    fn reset(&mut self) {}
}

/// Slot individual dentro de una [`InsertChain`].
pub struct InsertSlot {
    effect: Box<dyn AudioEffect>,
    pub bypass: bool,
}

impl InsertSlot {
    #[must_use]
    pub fn new(effect: Box<dyn AudioEffect>) -> Self {
        Self {
            effect,
            bypass: false,
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        self.effect.name()
    }

    #[must_use]
    pub fn latency_samples(&self) -> usize {
        if self.bypass {
            0
        } else {
            self.effect.latency_samples()
        }
    }
}

/// Cadena ordenada de insertos en serie.
#[derive(Default)]
pub struct InsertChain {
    slots: Vec<InsertSlot>,
    sample_rate: f32,
    max_block_size: usize,
}

impl InsertChain {
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            sample_rate: 48_000.0,
            max_block_size: 0,
        }
    }

    /// Añade un efecto al final de la cadena (preparándolo si ya estaba preparada).
    pub fn push(&mut self, mut effect: Box<dyn AudioEffect>) -> usize {
        if self.max_block_size > 0 {
            effect.prepare(self.sample_rate, self.max_block_size);
        }
        let idx = self.slots.len();
        self.slots.push(InsertSlot::new(effect));
        idx
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    pub fn set_bypass(&mut self, slot: usize, bypass: bool) {
        if let Some(s) = self.slots.get_mut(slot) {
            s.bypass = bypass;
        }
    }

    pub fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        self.sample_rate = sample_rate;
        self.max_block_size = max_block_size;
        for slot in &mut self.slots {
            slot.effect.prepare(sample_rate, max_block_size);
        }
    }

    pub fn reset(&mut self) {
        for slot in &mut self.slots {
            slot.effect.reset();
        }
    }

    /// Latencia total acumulada por los slots activos (no en bypass).
    #[must_use]
    pub fn total_latency_samples(&self) -> usize {
        self.slots.iter().map(InsertSlot::latency_samples).sum()
    }

    /// Procesa todos los slots activos en serie. Cero asignaciones.
    #[inline]
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32], sample_rate: f32) {
        for slot in &mut self.slots {
            if !slot.bypass {
                slot.effect.process(left, right, sample_rate);
            }
        }
    }
}
