//! Medición del oversampler: aliasing (energía FFT fuera de los armónicos)
//! y coste por bloque de 128 a 48 kHz, sin sobremuestreo contra 2×/4×/8×.
//!
//! `cargo run --release -p sinter-kit-dsp --example oversample_bench`

use sinter_kit_dsp::{Drive, FmVoice, OversampleFactor};
use std::time::Instant;

const SR: f32 = 48_000.0;
const N: usize = 16_384;
/// Fundamental centrada en bin FFT (1000 · 48000/16384 = 2929,6875 Hz): los
/// armónicos caen en múltiplos exactos y todo lo demás es alias/fuga.
const F0: f32 = 2929.6875;
const BIN: usize = 1000;

/// FFT radix-2 iterativa mínima para medir (fuera del hilo de audio).
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f64::consts::PI / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        for chunk in (0..n).step_by(len) {
            let (mut cwr, mut cwi) = (1.0, 0.0);
            for k in 0..len / 2 {
                let (a, b) = (chunk + k, chunk + k + len / 2);
                let (tr, ti) = (re[b] * cwr - im[b] * cwi, re[b] * cwi + im[b] * cwr);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let next = cwr * wr - cwi * wi;
                cwi = cwr * wi + cwi * wr;
                cwr = next;
            }
        }
        len <<= 1;
    }
}

/// Alias en dB respecto a la energía total: bins que no son armónico (±1).
fn alias_db(samples: &[f32], bin: usize) -> f64 {
    let mut re: Vec<f64> = samples.iter().map(|s| f64::from(*s)).collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let (mut total, mut alias) = (0.0, 0.0);
    for k in 1..N / 2 {
        let e = re[k] * re[k] + im[k] * im[k];
        total += e;
        let r = k % bin;
        if r > 1 && r < bin - 1 {
            alias += e;
        }
    }
    10.0 * (alias / total).log10()
}

fn sine(i: usize) -> f32 {
    (core::f32::consts::TAU * F0 * i as f32 / SR).sin() * 0.9
}

fn main() {
    println!("presupuesto bloque 128 @48kHz: 2667 µs");
    for factor in [
        OversampleFactor::Off,
        OversampleFactor::X2,
        OversampleFactor::X4,
        OversampleFactor::X8,
    ] {
        // Drive duro sobre seno agudo.
        let mut drive = Drive::new();
        drive.drive = 12.0;
        drive.set_oversample(factor);
        drive.snap_params();
        for i in 0..8_192 {
            drive.process(sine(i), SR);
        }
        let out: Vec<f32> = (8_192..8_192 + N)
            .map(|i| drive.process(sine(i), SR))
            .collect();
        let t = Instant::now();
        let reps = 20_000;
        let mut acc = 0.0f32;
        for r in 0..reps {
            for i in 0..128 {
                acc += drive.process(sine(r * 128 + i), SR);
            }
        }
        let drive_us = t.elapsed().as_secs_f64() * 1e6 / reps as f64;

        // FM brillante en nota aguda, ratios enteros (sidebands armónicos).
        let mut fm = FmVoice::new();
        fm.set_oversample(factor);
        fm.index = 6.0;
        for (i, op) in fm.ops.iter_mut().enumerate() {
            op.ratio = (i + 1) as f32;
            op.env.attack_s = 0.001;
            op.env.decay_s = 0.001;
            op.env.sustain = 1.0;
        }
        fm.note_on(585.9375); // bin 200: espectro FM dentro de banda a 4×/8×
        for _ in 0..8_192 {
            fm.process(SR);
        }
        let fm_out: Vec<f32> = (0..N).map(|_| fm.process(SR)).collect();
        let t = Instant::now();
        for _ in 0..reps {
            for _ in 0..128 {
                acc += fm.process(SR);
            }
        }
        let fm_us = t.elapsed().as_secs_f64() * 1e6 / reps as f64;

        println!(
            "{factor:?}: drive alias {:6.1} dB, {drive_us:6.1} µs/bloque | \
             FM alias {:6.1} dB, {fm_us:6.1} µs/bloque (acc {acc:.1})",
            alias_db(&out, BIN),
            alias_db(&fm_out, 200)
        );
    }
}
