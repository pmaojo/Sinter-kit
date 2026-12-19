//! Ejemplo: grafo de audio declarado, compilado a plan y ejecutado offline.
//!
//! Enseña: `demo/graph.yaml` -> validación -> plan topológico -> ejecución
//! por bloques sumando entradas según las aristas. El nodo instrumento corre
//! en el engine fino (`EngineHost`); efecto/mixer son procesadores Rust de
//! la app registrados por nombre (escape hatch). Correr:
//! `cargo run -p sinter-kit-graph --example graph_offline`
//! Salida esperada: orden del plan y pico/RMS del render offline.

use std::collections::HashMap;

use sinter_kit_dsp::{AdaaSoftClip, AdaaTanh};
use sinter_kit_engine::EngineHost;
use sinter_kit_graph::yaml::load_graph;
use sinter_kit_graph::NodeKind;
use sinter_kit_synth_api::{EngineEvent, SynthEngine};

/// Oscilador seno mínimo como motor registrado del nodo instrumento.
struct Sine {
    phase: f32,
    note: Option<u8>,
}

impl SynthEngine for Sine {
    fn process_block(&mut self, l: &mut [f32], r: &mut [f32], _e: &[EngineEvent], sr: f32) {
        let freq = self
            .note
            .map_or(0.0, |n| 440.0 * 2.0_f32.powf((f32::from(n) - 69.0) / 12.0));
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let s = (self.phase * std::f32::consts::TAU).sin() * 0.5;
            self.phase = (self.phase + freq / sr) % 1.0;
            *a += s;
            *b += s;
        }
    }
    fn note_on(&mut self, note: u8, _vel: f32) {
        self.note = Some(note);
    }
    fn note_off(&mut self, note: u8) {
        if self.note == Some(note) {
            self.note = None;
        }
    }
    fn reset(&mut self) {
        self.note = None;
    }
    fn name(&self) -> &str {
        "basic_synth"
    }
}

fn param(node: &sinter_kit_graph::Node, name: &str, default: f32) -> f32 {
    node.params
        .iter()
        .find(|(n, _)| n == name)
        .map_or(default, |(_, v)| *v)
}

/// Procesa un nodo según su tipo: instrumento en el engine fino,
/// efecto/mixer/salida como procesadores Rust de la app.
fn process_node(node: &sinter_kit_graph::Node, buf: &mut (Vec<f32>, Vec<f32>), sr: f32) {
    let total = buf.0.len();
    let (l, r) = buf;
    match node.kind {
        NodeKind::Instrument => {
            let mut host = EngineHost::new();
            let engine = host.register(Box::new(Sine {
                phase: 0.0,
                note: None,
            }));
            host.prepare(sr, 512);
            host.note_on(engine, 57, 0.9);
            let mut pos = 0;
            while pos < total {
                let end = (pos + 512).min(total);
                host.process_block(&mut l[pos..end], &mut r[pos..end], &[]);
                pos = end;
            }
        }
        NodeKind::Effect => {
            // Saturador ADAA del SDK; un reverb real sería otro registro.
            let drive = 1.0 + param(node, "drive", param(node, "mix", 0.3)) * 4.0;
            let (mut sl, mut sr2) = (AdaaTanh::new(), AdaaTanh::new());
            for s in l.iter_mut() {
                *s = sl.process(*s, drive);
            }
            for s in r.iter_mut() {
                *s = sr2.process(*s, drive);
            }
        }
        NodeKind::Mixer => {
            let level = param(node, "level", 0.8);
            for s in l.iter_mut().chain(r.iter_mut()) {
                *s *= level;
            }
        }
        NodeKind::Output => {
            // Master con soft-clip: la suma en paralelo no debe pasar de 1.
            let (mut cl, mut cr) = (AdaaSoftClip::default(), AdaaSoftClip::default());
            for s in l.iter_mut() {
                *s = cl.process(*s, 1.0);
            }
            for s in r.iter_mut() {
                *s = cr.process(*s, 1.0);
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let demo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../demo/graph.yaml");
    let graph = load_graph(&std::fs::read_to_string(demo)?)?;
    let plan = graph.compile()?;
    println!(
        "plan: {} -> salida '{}'",
        plan.order.join(" -> "),
        plan.output
    );

    let sr = 48_000.0f32;
    let total = sr as usize; // 1 segundo
    let index: HashMap<&str, usize> = graph
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    // Búfer estéreo por nodo; se procesa en el orden del plan.
    let mut buffers: Vec<(Vec<f32>, Vec<f32>)> = graph
        .nodes
        .iter()
        .map(|_| (vec![0.0; total], vec![0.0; total]))
        .collect();

    for id in &plan.order {
        let i = index[id.as_str()];
        let node = &graph.nodes[i];
        // Sumar entradas según aristas del plan.
        for &(from, to) in &plan.edges {
            if to == i {
                let (fl, fr) = buffers[from].clone();
                for (dst, src) in buffers[i].0.iter_mut().zip(&fl) {
                    *dst += src;
                }
                for (dst, src) in buffers[i].1.iter_mut().zip(&fr) {
                    *dst += src;
                }
            }
        }
        process_node(node, &mut buffers[i], sr);
    }

    let out = &buffers[index[plan.output.as_str()]].0;
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let rms = (out.iter().map(|s| s * s).sum::<f32>() / total as f32).sqrt();
    println!("render offline 1 s: pico {peak:.3}, RMS {rms:.3}");
    assert!(peak > 0.05 && rms > 0.01, "el grafo debe sonar");
    Ok(())
}
