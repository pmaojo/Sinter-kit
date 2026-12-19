//! Voz FM de 4 operadores senoidales con envolvente por operador.
//! Algoritmos básicos; el operador 0 es portadora en `Stack`/`Pairs`.

use super::Adsr;
use core::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FmAlgorithm {
    /// 3 → 2 → 1 → 0 (cadena).
    Stack,
    /// 1 → 0 y 3 → 2, dos portadoras.
    Pairs,
    /// 1, 2 y 3 modulan a 0 en paralelo.
    Parallel,
    /// Cuatro portadoras (aditivo senoidal).
    Additive,
}

/// Un operador: ratio de frecuencia, nivel y su envolvente.
#[derive(Debug, Clone, Copy)]
pub struct FmOperator {
    pub ratio: f32,
    pub level: f32,
    pub env: Adsr,
    phase: f32,
}

impl FmOperator {
    #[must_use]
    pub fn new(ratio: f32, level: f32) -> Self {
        Self {
            ratio,
            level,
            env: Adsr::default(),
            phase: 0.0,
        }
    }
}

/// Voz FM monofónica; parámetros públicos, sin asignar en `process`.
#[derive(Debug, Clone)]
pub struct FmVoice {
    pub ops: [FmOperator; 4],
    pub algorithm: FmAlgorithm,
    /// Índice de modulación global (radianes a nivel 1).
    pub index: f32,
    /// Realimentación del operador 3 (0..1).
    pub feedback: f32,
    pub freq: f32,
    pub gain: f32,
    fb: f32,
}

impl FmVoice {
    #[must_use]
    pub fn new() -> Self {
        let mut ops = [
            FmOperator::new(1.0, 1.0),
            FmOperator::new(2.0, 0.8),
            FmOperator::new(3.01, 0.5),
            FmOperator::new(4.0, 0.3),
        ];
        ops[0].env = Adsr::new(0.005, 0.6, 0.5, 0.3);
        ops[1].env = Adsr::new(0.002, 0.35, 0.15, 0.2);
        ops[2].env = Adsr::new(0.002, 0.2, 0.05, 0.15);
        ops[3].env = Adsr::new(0.001, 0.12, 0.0, 0.1);
        Self {
            ops,
            algorithm: FmAlgorithm::Stack,
            index: 3.0,
            feedback: 0.0,
            freq: 440.0,
            gain: 0.8,
            fb: 0.0,
        }
    }

    pub fn note_on(&mut self, freq: f32) {
        self.freq = freq.max(1.0);
        for op in &mut self.ops {
            op.phase = 0.0;
            op.env.trigger();
        }
        self.fb = 0.0;
    }

    pub fn note_off(&mut self) {
        for op in &mut self.ops {
            op.env.release();
        }
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.ops.iter().any(|op| op.env.is_active())
    }

    fn op_out(&mut self, i: usize, modulation: f32, sample_rate: f32) -> f32 {
        let op = &mut self.ops[i];
        let level = op.env.process(sample_rate) * op.level.max(0.0);
        let out = libm::sinf(TAU * op.phase + modulation) * level;
        let dt = (self.freq * op.ratio.max(0.001) / sample_rate).clamp(0.0, 0.49);
        op.phase = (op.phase + dt).rem_euclid(1.0);
        out
    }

    pub fn process(&mut self, sample_rate: f32) -> f32 {
        let idx = self.index.clamp(0.0, 24.0);
        let fb_mod = self.fb * self.feedback.clamp(0.0, 1.0) * idx;
        let out = match self.algorithm {
            FmAlgorithm::Stack => {
                let o3 = self.op_out(3, fb_mod, sample_rate);
                self.fb = o3;
                let o2 = self.op_out(2, o3 * idx, sample_rate);
                let o1 = self.op_out(1, o2 * idx, sample_rate);
                self.op_out(0, o1 * idx, sample_rate)
            }
            FmAlgorithm::Pairs => {
                let o3 = self.op_out(3, fb_mod, sample_rate);
                self.fb = o3;
                let o2 = self.op_out(2, o3 * idx, sample_rate);
                let o1 = self.op_out(1, 0.0, sample_rate);
                let o0 = self.op_out(0, o1 * idx, sample_rate);
                (o0 + o2) * 0.7
            }
            FmAlgorithm::Parallel => {
                let o3 = self.op_out(3, fb_mod, sample_rate);
                self.fb = o3;
                let o2 = self.op_out(2, 0.0, sample_rate);
                let o1 = self.op_out(1, 0.0, sample_rate);
                self.op_out(0, (o1 + o2 + o3) * idx * 0.5, sample_rate)
            }
            FmAlgorithm::Additive => {
                let mut sum = 0.0;
                for i in (0..4).rev() {
                    let m = if i == 3 { fb_mod } else { 0.0 };
                    let o = self.op_out(i, m, sample_rate);
                    if i == 3 {
                        self.fb = o;
                    }
                    sum += o;
                }
                sum * 0.5
            }
        };
        (out * self.gain).clamp(-1.5, 1.5)
    }
}

impl Default for FmVoice {
    fn default() -> Self {
        Self::new()
    }
}
