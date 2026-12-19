//! Ejemplo: patch modular cableado estilo patchbay, ejecutado por el
//! runtime RT del grafo enchufado en el motor fino, render offline a WAV.
//!
//! Correr: `cargo run --release -p sinter-kit-graph --example graph_offline [salida.wav]`
//! Salida: plan, pico/RMS del WAV y coste µs/bloque de 128 a 48 kHz
//! (la medición solo es representativa en release).

use std::io::Write;
use std::time::Instant;

use sinter_kit_engine::EngineHost;
use sinter_kit_graph::yaml::load_graph;
use sinter_kit_graph::{modular_patch, GraphRuntime};
use sinter_kit_synth_api::SynthEngine;

const SR: f32 = 48_000.0;
const BLOCK: usize = 128;

fn peak_rms(buf: &[f32]) -> (f32, f32) {
    let peak = buf.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
    (peak, rms)
}

fn write_wav(path: &str, left: &[f32], right: &[f32]) -> std::io::Result<()> {
    let frames = left.len().min(right.len());
    let mut wav = Vec::with_capacity(44 + frames * 4);
    wav.extend(b"RIFF");
    wav.extend((36 + frames as u32 * 4).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes()); // PCM
    wav.extend(2u16.to_le_bytes()); // estéreo
    wav.extend((SR as u32).to_le_bytes());
    wav.extend(((SR as u32) * 4).to_le_bytes());
    wav.extend(4u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend((frames as u32 * 4).to_le_bytes());
    for i in 0..frames {
        for s in [left[i], right[i]] {
            wav.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
    }
    std::fs::File::create(path)?.write_all(&wav)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1) Patch modular (aristas estilo patchbay + feedback declarado),
    //    runtime como SynthEngine dentro del motor fino.
    let graph = modular_patch();
    let runtime = GraphRuntime::build(&graph)?;
    println!(
        "plan: {} (feedback: {} arista, 1 bloque)",
        runtime.plan().order.join(" -> "),
        runtime.plan().feedback_edges.len()
    );
    // Mando atómico de cutoff para el "hilo de control" (aquí, entre bloques).
    let cutoff = runtime.param_handle("filter", "cutoff").expect("cutoff");
    let mut host = EngineHost::new();
    let engine = host.register(Box::new(runtime));
    host.prepare(SR, BLOCK);
    host.note_on(engine, 45, 0.9); // La2

    let seconds = 2usize;
    let total = SR as usize * seconds;
    let (mut left, mut right) = (vec![0.0f32; total], vec![0.0f32; total]);
    let mut pos = 0;
    while pos < total {
        let t = pos as f32 / SR;
        cutoff.set(600.0 + 2_600.0 * (t / seconds as f32).min(1.0)); // barrido
        if pos == total * 3 / 4 {
            host.note_off(engine, 45);
        }
        let end = (pos + BLOCK).min(total);
        host.process_block(&mut left[pos..end], &mut right[pos..end], &[]);
        pos = end;
    }
    let (peak, rms) = peak_rms(&left);
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "graph_render.wav".into());
    write_wav(&path, &left, &right)?;
    println!("modular 2 s: pico {peak:.3}, RMS {rms:.3} -> {path}");
    assert!(peak > 0.05 && rms > 0.01, "el patch debe sonar");

    // 2) El grafo declarado en demo/graph.yaml, mismo runtime.
    let demo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../demo/graph.yaml");
    let mut demo_rt = GraphRuntime::build(&load_graph(&std::fs::read_to_string(demo)?)?)?;
    demo_rt.prepare(SR, BLOCK);
    demo_rt.note_on(57, 0.9);
    let (mut l, mut r) = (vec![0.0f32; SR as usize], vec![0.0f32; SR as usize]);
    for (cl, cr) in l.chunks_mut(BLOCK).zip(r.chunks_mut(BLOCK)) {
        demo_rt.process(cl, cr);
    }
    let (peak, rms) = peak_rms(&l);
    println!("demo/graph.yaml 1 s: pico {peak:.3}, RMS {rms:.3}");
    assert!(peak > 0.05 && rms > 0.01, "el grafo YAML debe sonar");

    // 3) Coste del patch representativo: bloque 128 a 48 kHz.
    let mut bench = GraphRuntime::build(&modular_patch())?;
    bench.prepare(SR, BLOCK);
    bench.note_on(45, 0.9);
    let (mut bl, mut br) = ([0.0f32; BLOCK], [0.0f32; BLOCK]);
    for _ in 0..200 {
        bl.fill(0.0);
        br.fill(0.0);
        bench.process(&mut bl, &mut br);
    }
    let blocks = 5_000;
    let start = Instant::now();
    for _ in 0..blocks {
        bl.fill(0.0);
        br.fill(0.0);
        bench.process(&mut bl, &mut br);
        std::hint::black_box(&bl);
    }
    let us = start.elapsed().as_secs_f64() * 1e6 / f64::from(blocks);
    println!(
        "coste modular: {us:.1} µs/bloque128 a 48 kHz (presupuesto 2667 µs, {:.2} %)",
        us / 26.67
    );
    Ok(())
}
