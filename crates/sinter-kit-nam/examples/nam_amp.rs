//! Render offline: `cargo run -p sinter-kit-nam --example nam_amp -- [modelo.nam] [calidad]`
//! El modelo se pasa por ruta; ninguno va incluido en el repo. Escribe nam_render.wav.
use sinter_kit_nam::NamAmp;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(path) = args.get(1).cloned() else {
        eprintln!("uso: cargo run -p sinter-kit-nam --example nam_amp -- <modelo.nam> [calidad]");
        std::process::exit(2);
    };
    let quality: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let mut amp = NamAmp::from_path(std::path::Path::new(&path), quality)
        .unwrap_or_else(|e| panic!("{path}: {e}"));
    println!(
        "{} [{}] {} Hz, receptive field {}",
        amp.metadata().name,
        amp.metadata().architecture,
        amp.metadata().sample_rate,
        amp.receptive_field()
    );
    // DI sintética: riff de palm mutes graves.
    let sr = 48_000usize;
    let mut buf = vec![0.0f32; sr * 2];
    for (i, s) in buf.iter_mut().enumerate() {
        let t = i as f32 / sr as f32;
        let beat = (t * 4.0).fract();
        let env = (-beat * 18.0).exp();
        *s = 0.5 * env * (2.0 * std::f32::consts::PI * 82.4 * t).sin();
    }
    let start = std::time::Instant::now();
    for block in buf.chunks_mut(128) {
        amp.process_in_place(block);
    }
    let elapsed = start.elapsed();
    let peak = buf.iter().fold(0.0f32, |a, s| a.max(s.abs()));
    let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
    println!(
        "pico {peak:.3} RMS {rms:.3} coste {:.1} µs/bloque128",
        elapsed.as_secs_f64() * 1e6 / (buf.len() / 128) as f64
    );
    let mut wav = Vec::new();
    let data = (buf.len() * 2) as u32;
    wav.extend(b"RIFF");
    wav.extend((36 + data).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend((sr as u32).to_le_bytes());
    wav.extend((sr as u32 * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(data.to_le_bytes());
    for s in &buf {
        wav.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::File::create("nam_render.wav")
        .unwrap()
        .write_all(&wav)
        .unwrap();
    println!("nam_render.wav escrito");
}
