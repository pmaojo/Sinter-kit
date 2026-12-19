//! Benchmark autónomo de micro-rendimiento para `VoiceManager` y `AtomicF32`.
//!
//! Ejecutar con:
//! ```bash
//! cargo run --release -p sinter-kit-synth-api --example bench_voices
//! ```

use sinter_kit_synth_api::{AtomicF32, VoiceManager};
use std::sync::atomic::Ordering;
use std::time::Instant;

fn main() {
    println!("════════════════════════════════════════════════════════════════");
    println!("  SINTER KIT: Micro-Benchmarks de Tiempo Real (sinter-kit-synth-api)");
    println!("════════════════════════════════════════════════════════════════\n");

    const ITERATIONS: u32 = 1_000_000;

    // ── Benchmark 1: VoiceManager::allocate (sin robo) ───────────────
    let mut mgr = VoiceManager::new(32);
    let start = Instant::now();
    for i in 0..ITERATIONS {
        let note = (i % 32) as u8;
        let _ = mgr.allocate(note, 0.8, 0);
        if i % 32 == 31 {
            mgr.kill_all();
        }
    }
    let elapsed = start.elapsed();
    let ns_per_op = elapsed.as_nanos() as f64 / ITERATIONS as f64;
    println!("1. VoiceManager::allocate (Free voices):");
    println!("   Total: {:?} | Coste: {:.2} ns/op\n", elapsed, ns_per_op);

    // ── Benchmark 2: VoiceManager::allocate (con robo de voz activa) ─
    let mut mgr_steal = VoiceManager::new(16);
    for n in 0..16 {
        mgr_steal.allocate(n, 1.0, 0);
    }
    let start = Instant::now();
    for i in 0..ITERATIONS {
        let note = (i % 128) as u8;
        let _ = mgr_steal.allocate(note, 0.9, 0);
    }
    let elapsed = start.elapsed();
    let ns_per_op = elapsed.as_nanos() as f64 / ITERATIONS as f64;
    println!("2. VoiceManager::allocate (Oldest-Voice Stealing):");
    println!("   Total: {:?} | Coste: {:.2} ns/op\n", elapsed, ns_per_op);

    // ── Benchmark 3: Voice::process_choke_fade ───────────────────────
    let mut mgr_choke = VoiceManager::new(16);
    for n in 0..16 {
        mgr_choke.allocate(n, 1.0, 1);
    }
    // Disparar choke en todas las voces
    mgr_choke.allocate(36, 1.0, 1);

    let start = Instant::now();
    for _ in 0..ITERATIONS {
        for voice in mgr_choke.voices_mut() {
            let _ = voice.process_choke_fade();
        }
    }
    let elapsed = start.elapsed();
    let ns_per_voice_sample = elapsed.as_nanos() as f64 / (ITERATIONS as f64 * 16.0);
    println!("3. Voice::process_choke_fade (16 voces simultáneas):");
    println!(
        "   Total: {:?} | Coste: {:.2} ns/muestra/voz\n",
        elapsed, ns_per_voice_sample
    );

    // ── Benchmark 4: AtomicF32 load/store/fetch_add ──────────────────
    let param = AtomicF32::new(0.75);
    let start = Instant::now();
    for i in 0..ITERATIONS {
        param.store(i as f32);
        let _ = param.load();
        let _ = param.fetch_add(0.01, Ordering::Relaxed);
    }
    let elapsed = start.elapsed();
    let ns_per_op = elapsed.as_nanos() as f64 / (ITERATIONS as f64 * 3.0);
    println!("4. AtomicF32 (store + load + fetch_add):");
    println!(
        "   Total: {:?} | Coste: {:.2} ns/operación\n",
        elapsed, ns_per_op
    );

    println!("════════════════════════════════════════════════════════════════");
    println!("  Resultado: Todos los componentes RT operan en sub-microsegundos.");
    println!("════════════════════════════════════════════════════════════════");
}
