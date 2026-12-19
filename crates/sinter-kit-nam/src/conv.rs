//! Inferencia WaveNet NAM (incluye la forma A2/A2-Lite verificada con los
//! modelos locales reales): convoluciones dilatadas causales, mezcla de
//! condición, residual 1x1 y suma de skips a la cabeza. Sin asignar en
//! `process_sample`: historias y scratch se preasignan al cargar.

use crate::error::{NamError, Result};
use serde_json::Value;

#[derive(Clone, Copy)]
pub enum Activation {
    Tanh,
    Relu,
    LeakyRelu(f32),
    Sigmoid,
    Silu,
}

impl Activation {
    pub fn apply(self, x: f32) -> f32 {
        match self {
            Self::Tanh => x.tanh(),
            Self::Relu => x.max(0.0),
            Self::LeakyRelu(s) => {
                if x >= 0.0 {
                    x
                } else {
                    x * s
                }
            }
            Self::Sigmoid => 1.0 / (1.0 + (-x).exp()),
            Self::Silu => x / (1.0 + (-x).exp()),
        }
    }
    pub fn parse(v: &Value) -> Result<Self> {
        let (name, slope) = match v {
            Value::String(s) => (s.as_str(), 0.01),
            Value::Object(o) => (
                o.get("type").and_then(Value::as_str).unwrap_or(""),
                o.get("negative_slope")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.01) as f32,
            ),
            _ => ("", 0.01),
        };
        Ok(match name {
            "Tanh" => Self::Tanh,
            "ReLU" => Self::Relu,
            "LeakyReLU" => Self::LeakyRelu(slope),
            "Sigmoid" => Self::Sigmoid,
            "SiLU" | "Swish" => Self::Silu,
            other => return Err(NamError::Unsupported(format!("activación {other}"))),
        })
    }
}

pub struct Cursor<'a> {
    pub weights: &'a [f32],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(weights: &'a [f32]) -> Self {
        Self { weights, pos: 0 }
    }
    pub fn take(&mut self, n: usize) -> Result<Vec<f32>> {
        let end = self.pos.checked_add(n).filter(|e| *e <= self.weights.len());
        let Some(end) = end else {
            return Err(NamError::Invalid(format!(
                "pesos insuficientes: faltan {} de {}",
                n,
                self.weights.len() - self.pos
            )));
        };
        let out = self.weights[self.pos..end].to_vec();
        self.pos = end;
        Ok(out)
    }
    pub fn remaining(&self) -> usize {
        self.weights.len() - self.pos
    }
}

pub struct Conv {
    pub in_ch: usize,
    pub out_ch: usize,
    pub kernel: usize,
    pub dilation: usize,
    /// Layout NAM: [out][in][tap], tap 0 = más antiguo.
    pub weights: Vec<f32>,
    pub bias: Vec<f32>,
    history: Vec<f32>,
    frames: usize,
    pos: usize,
}

impl Conv {
    pub fn new(
        in_ch: usize,
        out_ch: usize,
        kernel: usize,
        dilation: usize,
        bias: bool,
        cur: &mut Cursor,
    ) -> Result<Self> {
        let weights = cur.take(out_ch * in_ch * kernel)?;
        let bias = if bias { cur.take(out_ch)? } else { Vec::new() };
        let frames = dilation * (kernel - 1) + 1 + 256;
        Ok(Self {
            in_ch,
            out_ch,
            kernel,
            dilation,
            weights,
            bias,
            history: vec![0.0; frames * in_ch],
            frames,
            pos: 0,
        })
    }
    pub fn reset(&mut self) {
        self.history.fill(0.0);
        self.pos = 0;
    }
    pub fn process_block(&mut self, input: &[f32], frames: usize, out: &mut [f32]) {
        for f in 0..frames {
            let dst = ((self.pos + f) % self.frames) * self.in_ch;
            self.history[dst..dst + self.in_ch]
                .copy_from_slice(&input[f * self.in_ch..(f + 1) * self.in_ch]);
        }
        for f in 0..frames {
            for o in 0..self.out_ch {
                out[f * self.out_ch + o] = if self.bias.is_empty() {
                    0.0
                } else {
                    self.bias[o]
                };
            }
        }
        for k in 0..self.kernel {
            let back = self.dilation * (self.kernel - 1 - k);
            for f in 0..frames {
                let src_frame = (self.pos + f + self.frames - back % self.frames) % self.frames;
                let src = &self.history[src_frame * self.in_ch..];
                for o in 0..self.out_ch {
                    let w = &self.weights[(o * self.in_ch) * self.kernel + k..];
                    let mut acc = 0.0f32;
                    for i in 0..self.in_ch {
                        acc += w[i * self.kernel] * src[i];
                    }
                    out[f * self.out_ch + o] += acc;
                }
            }
        }
        self.pos = (self.pos + frames) % self.frames;
    }
}

pub fn usize_at(v: &Value, key: &str) -> Result<usize> {
    v.get(key)
        .and_then(Value::as_u64)
        .map(|n| n as usize)
        .ok_or_else(|| NamError::Invalid(format!("falta {key}")))
}

pub fn film_active(v: &Value) -> bool {
    v.get("active").and_then(Value::as_bool).unwrap_or(false)
}
