//! Proceso por bloques y contrato `SynthEngine` del runtime.

use sinter_kit_synth_api::{EngineEvent, SynthEngine};

use super::GraphRuntime;

impl GraphRuntime {
    /// Procesa sumando a `left`/`right` (contrato aditivo del SDK).
    /// Bloques mayores que el preparado se trocean sin asignar; el
    /// feedback retarda un trozo preparado, no el bloque del host.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len());
        let mut pos = 0;
        while pos < frames {
            let n = (frames - pos).min(self.max_block);
            self.process_chunk(&mut left[pos..pos + n], &mut right[pos..pos + n]);
            pos += n;
        }
    }

    fn process_chunk(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len();
        let sr = self.sample_rate;
        let coeff = 1.0 - (-(frames as f32) / (sr * 0.010)).exp();
        for &idx in &self.plan.order_idx {
            self.buffers[idx][0][..frames].fill(0.0);
            self.buffers[idx][1][..frames].fill(0.0);
            for k in 0..self.nodes[idx].incoming.len() {
                let from = self.nodes[idx].incoming[k];
                for i in 0..frames {
                    let (a, b) = (self.buffers[from][0][i], self.buffers[from][1][i]);
                    self.buffers[idx][0][i] += a;
                    self.buffers[idx][1][i] += b;
                }
            }
            for k in 0..self.nodes[idx].feedback_in.len() {
                let fi = self.nodes[idx].feedback_in[k];
                let (gain, len) = (
                    self.feedback[fi].edge.gain,
                    self.feedback[fi].len.min(frames),
                );
                for i in 0..len {
                    let (a, b) = (self.feedback[fi].buf[0][i], self.feedback[fi].buf[1][i]);
                    self.buffers[idx][0][i] += a * gain;
                    self.buffers[idx][1][i] += b * gain;
                }
            }
            let node = &mut self.nodes[idx];
            for (slot, value) in node.params.iter_mut().zip(node.values.iter_mut()) {
                let target = slot
                    .value
                    .load_finite(slot.smoothed)
                    .clamp(slot.min, slot.max);
                slot.smoothed = if slot.snap {
                    target
                } else {
                    slot.smoothed + (target - slot.smoothed) * coeff
                };
                *value = slot.smoothed;
            }
            let has_input = node.has_input;
            let [bl, br] = &mut self.buffers[idx];
            node.block.process(
                &mut bl[..frames],
                &mut br[..frames],
                &node.values,
                sr,
                has_input,
            );
        }
        // Guardar la copia que leerá el feedback en el bloque siguiente.
        for fi in 0..self.feedback.len() {
            let from = self.feedback[fi].edge.from;
            for ch in 0..2 {
                for i in 0..frames {
                    let s = self.buffers[from][ch][i];
                    self.feedback[fi].buf[ch][i] = if s.is_finite() { s } else { 0.0 };
                }
            }
            self.feedback[fi].len = frames;
        }
        let out = self.plan.output_idx;
        for i in 0..frames {
            let (a, b) = (self.buffers[out][0][i], self.buffers[out][1][i]);
            left[i] += if a.is_finite() { a } else { 0.0 };
            right[i] += if b.is_finite() { b } else { 0.0 };
        }
    }
}

impl SynthEngine for GraphRuntime {
    fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        GraphRuntime::prepare(self, sample_rate, max_block_size);
    }
    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        _sample_rate: f32,
    ) {
        for event in events {
            if let (Some(note), Some(vel)) = (event.note(), event.velocity()) {
                if event.is_note_on() {
                    self.note_on(note, vel);
                }
            } else if event.is_note_off() {
                if let Some(note) = event.note() {
                    self.note_off(note);
                }
            }
        }
        self.process(output_l, output_r);
    }
    fn note_on(&mut self, note: u8, velocity: f32) {
        self.note = Some(note);
        for node in &mut self.nodes {
            node.block.note_on(note, velocity);
        }
    }
    fn note_off(&mut self, note: u8) {
        if self.note == Some(note) {
            self.note = None;
        }
        for node in &mut self.nodes {
            node.block.note_off(note);
        }
    }
    fn reset(&mut self) {
        self.note = None;
        for fb in &mut self.feedback {
            fb.buf[0].fill(0.0);
            fb.buf[1].fill(0.0);
            fb.len = 0;
        }
        for node in &mut self.nodes {
            node.block.reset(self.sample_rate);
            for slot in &mut node.params {
                slot.smoothed = slot
                    .value
                    .load_finite(slot.smoothed)
                    .clamp(slot.min, slot.max);
            }
        }
    }
    fn active_voice_count(&self) -> usize {
        usize::from(self.note.is_some() || self.nodes.iter().any(|n| n.block.active()))
    }
    fn latency_samples(&self) -> usize {
        // Aproximación declarada: el mayor retardo de oversampling de un
        // drive del grafo (los caminos en paralelo pueden diferir).
        self.nodes
            .iter()
            .map(|n| n.block.latency())
            .max()
            .unwrap_or(0)
    }
    fn name(&self) -> &str {
        "sinter-kit-graph"
    }
}
