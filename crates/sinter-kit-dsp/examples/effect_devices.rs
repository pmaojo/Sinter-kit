//! Dispositivos de efecto del registro: render offline de varios
//! dispositivos (y una cadena) con pico/RMS por dispositivo.
//! `cargo run -p sinter-kit-dsp --example effect_devices`

use sinter_kit_dsp::{create_effect, effect_registry};

const SR: f32 = 48_000.0;

fn input(i: usize) -> (f32, f32) {
    let t = i as f32 / SR;
    // Frase de notas con armónicos + golpes periódicos.
    let notes = [110.0, 164.81, 220.0, 329.63];
    let freq = notes[(i / 12_000) % notes.len()];
    let mut x = 0.45 * (2.0 * std::f32::consts::PI * freq * t).sin()
        + 0.2 * (2.0 * std::f32::consts::PI * freq * 2.0 * t).sin()
        + 0.1 * (2.0 * std::f32::consts::PI * freq * 3.0 * t).sin();
    if i.is_multiple_of(6_000) {
        x += 0.8;
    }
    (x, x * 0.85)
}

fn render_chain(ids: &[&str]) -> (f32, f32) {
    let mut devices: Vec<_> = ids
        .iter()
        .map(|id| create_effect(id, SR).expect("registrado"))
        .collect();
    let (mut peak, mut sum_sq) = (0.0f32, 0.0f64);
    for i in 0..48_000 {
        let mut x = input(i);
        for dev in &mut devices {
            x = dev.process(x);
        }
        peak = peak.max(x.0.abs()).max(x.1.abs());
        sum_sq += f64::from(x.0 * x.0 + x.1 * x.1) * 0.5;
    }
    (peak, (sum_sq / 48_000.0).sqrt() as f32)
}

fn main() {
    println!("registro: {} dispositivos", effect_registry().len());
    for id in [
        "compressor",
        "multiband_compressor",
        "graphic_eq",
        "tilt_eq",
        "overdrive",
        "redux",
        "delay",
        "reverb",
        "phaser_flanger",
        "rotary",
        "stutter",
        "binaural_panner",
    ] {
        let (peak, rms) = render_chain(&[id]);
        println!("{id:<24} pico {peak:.3}  RMS {rms:.3}");
    }
    let chain = [
        "gate",
        "channel_eq",
        "saturator",
        "chorus",
        "delay",
        "limiter",
    ];
    let (peak, rms) = render_chain(&chain);
    println!(
        "cadena {} -> pico {peak:.3}  RMS {rms:.3}",
        chain.join(" > ")
    );
}
