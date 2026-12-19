//! Inferencia LSTM NAM: celdas PyTorch (i, f, g, o) con estado inicial
//! guardado en los pesos, como en el formato .nam.

use crate::conv::Cursor;
use crate::error::{NamError, Result};
use serde_json::Value;

struct Cell {
    input: usize,
    hidden: usize,
    w: Vec<f32>,
    b: Vec<f32>,
    h: Vec<f32>,
    c: Vec<f32>,
    gates: Vec<f32>,
}

pub struct Lstm {
    cells: Vec<Cell>,
    head_w: Vec<f32>,
    head_b: f32,
    scratch: Vec<f32>,
}

fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

impl Lstm {
    pub fn parse(config: &Value, weights: &[f32]) -> Result<Self> {
        let get = |k: &str| {
            config
                .get(k)
                .and_then(Value::as_u64)
                .map(|n| n as usize)
                .ok_or_else(|| NamError::Invalid(format!("falta {k} en LSTM")))
        };
        let (num_layers, hidden) = (get("num_layers")?, get("hidden_size")?);
        let mut cur = Cursor::new(weights);
        let mut cells = Vec::new();
        for layer in 0..num_layers {
            let input = if layer == 0 { 1 } else { hidden };
            let w = cur.take(4 * hidden * (input + hidden))?;
            let b = cur.take(4 * hidden)?;
            let h = cur.take(hidden)?;
            let c = cur.take(hidden)?;
            cells.push(Cell {
                input,
                hidden,
                w,
                b,
                h,
                c,
                gates: vec![0.0; 4 * hidden],
            });
        }
        let head_w = cur.take(hidden)?;
        let head_b = cur.take(1)?[0];
        if cur.remaining() != 0 {
            return Err(NamError::Invalid(format!(
                "sobran {} pesos tras LSTM",
                cur.remaining()
            )));
        }
        Ok(Self {
            cells,
            head_w,
            head_b,
            scratch: vec![0.0; hidden],
        })
    }

    pub fn reset(&mut self) {
        for cell in &mut self.cells {
            cell.h.fill(0.0);
            cell.c.fill(0.0);
        }
    }

    pub fn process_sample(&mut self, x: f32) -> f32 {
        self.scratch[0] = x;
        let mut input_len = 1usize;
        for cell in &mut self.cells {
            let (h, cols) = (cell.hidden, cell.input + cell.hidden);
            for g in 0..4 * h {
                let mut acc = cell.b[g];
                for j in 0..cell.input {
                    acc += cell.w[g * cols + j] * self.scratch[j];
                }
                for j in 0..h {
                    acc += cell.w[g * cols + cell.input + j] * cell.h[j];
                }
                cell.gates[g] = acc;
            }
            for i in 0..h {
                cell.c[i] = sigmoid(cell.gates[h + i]) * cell.c[i]
                    + sigmoid(cell.gates[i]) * cell.gates[2 * h + i].tanh();
                cell.h[i] = sigmoid(cell.gates[3 * h + i]) * cell.c[i].tanh();
            }
            self.scratch[..h].copy_from_slice(&cell.h);
            input_len = h;
        }
        self.head_b
            + self.head_w[..input_len]
                .iter()
                .zip(&self.scratch)
                .map(|(w, h)| w * h)
                .sum::<f32>()
    }
}
