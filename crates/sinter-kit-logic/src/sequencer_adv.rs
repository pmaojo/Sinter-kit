//! Secuenciador avanzado: condiciones por paso (probabilidad, ciclo N:M,
//! *fill*) y pistas polimétricas con longitudes independientes.

use crate::sequencer::Step;

/// Condición de disparo de un paso (estilo *trig conditions* de groovebox).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum StepCondition {
    /// Siempre se dispara.
    #[default]
    Always,
    /// Probabilidad en `0.0..=1.0` evaluada con PRNG determinista.
    Probability(f32),
    /// Se dispara en la repetición `hit` (1-based) de cada `cycle` vueltas.
    /// Ejemplo: `Every { hit: 2, cycle: 4 }` dispara en las vueltas 2, 6, 10…
    Every { hit: u32, cycle: u32 },
    /// Solo se dispara cuando `fill_active` es `true`.
    Fill,
    /// Solo se dispara cuando `fill_active` es `false`.
    NotFill,
}

/// Paso enriquecido con condición de disparo y microtiming en fracción de paso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConditionalStep {
    pub step: Step,
    pub condition: StepCondition,
    /// Desplazamiento en fracción de paso (`-0.5..=0.5`).
    pub micro_offset: f32,
}

impl ConditionalStep {
    #[must_use]
    pub fn from_step(step: Step) -> Self {
        Self {
            step,
            condition: StepCondition::Always,
            micro_offset: 0.0,
        }
    }

    #[must_use]
    pub fn with_condition(mut self, condition: StepCondition) -> Self {
        self.condition = condition;
        self
    }

    #[must_use]
    pub fn with_micro(mut self, offset: f32) -> Self {
        self.micro_offset = offset.clamp(-0.5, 0.5);
        self
    }
}

/// Evento emitido por una pista polimétrica al avanzar un pulso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackTrigger {
    pub track_index: usize,
    pub step_index: usize,
    pub step: Step,
    pub micro_offset: f32,
}

/// Una pista con su propia longitud y contador de vueltas (polimetría).
#[derive(Debug, Clone)]
pub struct PolymeterTrack {
    pub steps: Vec<ConditionalStep>,
    pub muted: bool,
    cursor: usize,
    cycle: u32,
}

impl PolymeterTrack {
    #[must_use]
    pub fn new(steps: Vec<ConditionalStep>) -> Self {
        Self {
            steps,
            muted: false,
            cursor: 0,
            cycle: 0,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    #[must_use]
    pub fn cycle(&self) -> u32 {
        self.cycle
    }

    pub fn reset(&mut self) {
        self.cursor = 0;
        self.cycle = 0;
    }

    fn advance(&mut self, fill_active: bool, rng: &mut u64) -> Option<(usize, ConditionalStep)> {
        if self.steps.is_empty() {
            return None;
        }
        let idx = self.cursor % self.steps.len();
        let cycle_1 = self.cycle + 1;
        self.cursor = idx + 1;
        if self.cursor >= self.steps.len() {
            self.cursor = 0;
            self.cycle = self.cycle.wrapping_add(1);
        }
        if self.muted {
            return None;
        }
        let cs = self.steps[idx];
        cs.step.note?;
        let passes = match cs.condition {
            StepCondition::Always => true,
            StepCondition::Probability(p) => next_unit_f32(rng) < p.clamp(0.0, 1.0),
            StepCondition::Every { hit, cycle } => {
                let c = cycle.max(1);
                let h = hit.clamp(1, c);
                ((cycle_1 - 1) % c) + 1 == h
            }
            StepCondition::Fill => fill_active,
            StepCondition::NotFill => !fill_active,
        };
        passes.then_some((idx, cs))
    }
}

/// Secuenciador multipista polimétrico con evaluación de condiciones.
#[derive(Debug, Clone)]
pub struct PolymeterSequencer {
    pub tracks: Vec<PolymeterTrack>,
    pub fill_active: bool,
    rng_state: u64,
}

impl PolymeterSequencer {
    #[must_use]
    pub fn new(tracks: Vec<PolymeterTrack>, seed: u64) -> Self {
        Self {
            tracks,
            fill_active: false,
            rng_state: seed.max(1),
        }
    }

    pub fn reset(&mut self) {
        for t in &mut self.tracks {
            t.reset();
        }
    }

    /// Avanza todas las pistas un paso y devuelve los disparos que pasan
    /// su condición.
    pub fn tick(&mut self) -> Vec<TrackTrigger> {
        let mut out = Vec::new();
        for (track_index, track) in self.tracks.iter_mut().enumerate() {
            if let Some((step_index, cs)) = track.advance(self.fill_active, &mut self.rng_state) {
                out.push(TrackTrigger {
                    track_index,
                    step_index,
                    step: cs.step,
                    micro_offset: cs.micro_offset,
                });
            }
        }
        out
    }
}

fn next_unit_f32(state: &mut u64) -> f32 {
    // xorshift64* ligero y determinista para pruebas reproducibles.
    let mut x = *state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    let bits = x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40;
    (bits as f32) / ((1u32 << 24) as f32)
}
