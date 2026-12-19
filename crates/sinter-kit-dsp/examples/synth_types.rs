//! Una frase corta por tipo de síntesis del SDK, a WAV con pico/RMS:
//! sustractivo, FM, wavetable, aditivo, granular, cuerda, tubo,
//! membrana, drums y phase distortion. (Sample y NAM viven en sus
//! bloques/crate: `SamplePlayer`, `sinter-kit-nam`.)

use sinter_kit_dsp::{
    AdditiveVoice, DrumSynth, FmVoice, GranularVoice, KarplusString, Membrane,
    PhaseDistortionVoice, SynthVoice, Tube, Wave, WavetableVoice,
};
use std::io::Write;

const SR: f32 = 48_000.0;
const NOTES: [f32; 4] = [220.0, 261.63, 329.63, 440.0];
const NOTE_S: f32 = 0.45;

fn write_wav(name: &str, samples: &[f32]) {
    let mut bytes = Vec::with_capacity(44 + samples.len() * 2);
    let data_len = (samples.len() * 2) as u32;
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&(SR as u32).to_le_bytes());
    bytes.extend_from_slice(&((SR as u32) * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        // Dither triangular mínimo antes de cuantizar a 16 bits.
        let dither = (s.fract() - 0.5) / 32_768.0;
        let v = ((s + dither).clamp(-1.0, 1.0) * 32_767.0) as i16;
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    let path = format!("synth_types_{name}.wav");
    std::fs::File::create(&path)
        .and_then(|mut f| f.write_all(&bytes))
        .expect("escribir wav");
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let rms =
        (samples.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / samples.len() as f64).sqrt();
    println!("{name:<18} pico {peak:.3} RMS {rms:.3} -> {path}");
    assert!(
        peak > 0.03 && peak < 1.6 && rms > 0.003,
        "{name} fuera de rango"
    );
}

/// Frase de 4 notas: `on` dispara la nota, `off` la suelta a mitad.
fn phrase<V>(
    voice: &mut V,
    mut on: impl FnMut(&mut V, f32),
    mut off: impl FnMut(&mut V),
    mut tick: impl FnMut(&mut V) -> f32,
) -> Vec<f32> {
    let note_len = (SR * NOTE_S) as usize;
    let mut out = Vec::with_capacity(note_len * NOTES.len());
    for &freq in &NOTES {
        on(voice, freq);
        for i in 0..note_len {
            if i == note_len * 3 / 4 {
                off(voice);
            }
            out.push(tick(voice));
        }
    }
    out
}

fn main() {
    // Sustractivo (ya existía: SynthVoice).
    let mut v = SynthVoice::new(Wave::Saw);
    let gate = std::cell::Cell::new(0.0f32);
    let out = phrase(
        &mut v,
        |v, f| {
            v.osc.freq = f;
            gate.set(0.8);
        },
        |_| gate.set(0.0),
        |v| {
            v.vca.target = gate.get();
            v.process(SR)
        },
    );
    write_wav("subtractive", &out);

    let mut fm = FmVoice::new();
    let out = phrase(
        &mut fm,
        |v, f| v.note_on(f),
        |v| v.note_off(),
        |v| v.process(SR),
    );
    write_wav("fm", &out);

    let mut wt = WavetableVoice::new();
    let mut t = 0.0f32;
    let out = phrase(
        &mut wt,
        |v, f| v.note_on(f),
        |v| v.note_off(),
        |v| {
            t += 1.0 / SR;
            v.position = 0.5 + 0.5 * (t * 0.7).sin();
            v.process(SR)
        },
    );
    write_wav("wavetable", &out);

    let mut add = AdditiveVoice::new();
    add.preset_harmonic(1.2);
    let out = phrase(
        &mut add,
        |v, f| v.note_on(f),
        |v| v.note_off(),
        |v| v.process(SR),
    );
    write_wav("additive", &out);

    let mut gran = GranularVoice::new();
    gran.trigger();
    let total = (SR * NOTE_S) as usize * NOTES.len();
    let out: Vec<f32> = (0..total)
        .map(|i| {
            let seg = i / (total / NOTES.len());
            gran.position = 0.1 + 0.2 * seg as f32;
            gran.pitch = NOTES[seg] / 220.0;
            gran.process(SR)
        })
        .collect();
    write_wav("granular", &out);

    let mut string = KarplusString::new();
    let out = phrase(
        &mut string,
        |v, f| v.pluck(f, 0.9, SR),
        |_| {},
        |v| v.process(),
    );
    write_wav("karplus", &out);

    let mut tube = Tube::new();
    let out = phrase(
        &mut tube,
        |v, f| v.note_on(f, SR),
        |v| v.note_off(),
        |v| v.process(),
    );
    write_wav("tube", &out);

    let mut mem = Membrane::new();
    let out = phrase(
        &mut mem,
        |v, f| v.strike(f / 2.0, 1.0),
        |_| {},
        |v| v.process(SR),
    );
    write_wav("membrane", &out);

    let mut pd = PhaseDistortionVoice::new();
    let out = phrase(
        &mut pd,
        |v, f| v.note_on(f),
        |v| v.note_off(),
        |v| v.process(SR),
    );
    write_wav("phase_distortion", &out);

    // Drums: patrón de un compás a 120 BPM, dos vueltas.
    let mut drums = DrumSynth::new();
    let step_len = (SR * 0.125) as usize;
    let mut out = Vec::with_capacity(step_len * 32);
    for step in 0..32 {
        match step % 16 {
            0 | 8 => drums.trigger_kick(1.0),
            4 | 12 => drums.trigger_snare(0.95),
            14 => drums.trigger_hat(0.7, true),
            _ => {}
        }
        if step % 2 == 0 {
            drums.trigger_hat(0.55, false);
        }
        for _ in 0..step_len {
            out.push(drums.process(SR));
        }
    }
    write_wav("drums", &out);
}
