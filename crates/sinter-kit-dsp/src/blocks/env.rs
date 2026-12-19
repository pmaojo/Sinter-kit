//! Envolvente ADSR lineal compartida por las voces de síntesis.
//! Tiempos en segundos; sin asignar en `process`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

/// ADSR con parámetros públicos declarables.
#[derive(Debug, Clone, Copy)]
pub struct Adsr {
    pub attack_s: f32,
    pub decay_s: f32,
    pub sustain: f32,
    pub release_s: f32,
    level: f32,
    stage: Stage,
}

impl Adsr {
    #[must_use]
    pub fn new(attack_s: f32, decay_s: f32, sustain: f32, release_s: f32) -> Self {
        Self {
            attack_s,
            decay_s,
            sustain,
            release_s,
            level: 0.0,
            stage: Stage::Idle,
        }
    }

    pub fn trigger(&mut self) {
        self.stage = Stage::Attack;
    }

    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }

    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.stage != Stage::Idle
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        let dt = 1.0 / sample_rate.max(1.0);
        match self.stage {
            Stage::Idle => self.level = 0.0,
            Stage::Attack => {
                self.level += dt / self.attack_s.max(0.000_5);
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                let s = self.sustain.clamp(0.0, 1.0);
                self.level -= dt / self.decay_s.max(0.001) * (1.0 - s).max(0.05);
                if self.level <= s {
                    self.level = s;
                    self.stage = Stage::Sustain;
                }
            }
            Stage::Sustain => self.level = self.sustain.clamp(0.0, 1.0),
            Stage::Release => {
                self.level -= dt / self.release_s.max(0.001);
                if self.level <= 0.0 {
                    self.level = 0.0;
                    self.stage = Stage::Idle;
                }
            }
        }
        self.level
    }
}

impl Default for Adsr {
    fn default() -> Self {
        Self::new(0.005, 0.25, 0.6, 0.2)
    }
}
