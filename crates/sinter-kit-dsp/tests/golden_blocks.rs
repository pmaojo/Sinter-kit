//! Huellas golden de cada tipo de síntesis: si un refactor cambia el
//! timbre aunque los demás tests pasen, este falla y nombra el caso.
//! Regenerar solo con cambio de timbre intencionado:
//! `UPDATE_GOLDEN=1 cargo test -p sinter-kit-dsp --test golden_blocks`

use sinter_kit_dsp::{
    AdditiveVoice, Drive, DrumSynth, FmVoice, GranularVoice, KarplusString, Membrane, Oscillator,
    OversampleFactor, PhaseDistortionVoice, SynthVoice, Tube, Wave, WavetableVoice,
};
use sinter_kit_synth_api::{assert_golden_cases, fingerprint};

const SR: f32 = 48_000.0;
const NOTES: [f32; 4] = [220.0, 261.63, 329.63, 440.0];

/// Frase de 4 notas: `on` dispara, `off` suelta a mitad de cada nota.
fn phrase<V>(
    voice: &mut V,
    mut on: impl FnMut(&mut V, f32),
    mut off: impl FnMut(&mut V),
    mut tick: impl FnMut(&mut V) -> f32,
) -> u64 {
    let note_len = (SR * 0.3) as usize;
    let mut out = Vec::with_capacity(note_len * NOTES.len());
    for &freq in &NOTES {
        on(voice, freq);
        for i in 0..note_len {
            if i == note_len / 2 {
                off(voice);
            }
            out.push(tick(voice));
        }
    }
    assert!(out.iter().all(|s| s.is_finite()));
    fingerprint(&out)
}

fn cases() -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = Vec::new();
    let mut add = |name: &str, hash: u64| out.push((name.to_string(), hash));

    add(
        "oscillator saw",
        phrase(
            &mut Oscillator::new(Wave::Saw),
            |v, f| {
                v.freq = f;
                v.snap_params();
                v.reset();
            },
            |_| {},
            |v| v.process(SR),
        ),
    );
    add(
        "subtractive",
        phrase(
            &mut SynthVoice::new(Wave::Saw),
            |v, f| {
                v.osc.freq = f;
                v.snap_params();
            },
            |_| {},
            |v| v.process(SR),
        ),
    );
    add(
        "subtractive drift",
        phrase(
            &mut {
                let mut v = SynthVoice::new(Wave::Saw);
                v.set_voice_id(3);
                v.drift_amount = 1.0;
                v
            },
            |v, f| {
                v.osc.freq = f;
                v.snap_params();
            },
            |_| {},
            |v| v.process(SR),
        ),
    );
    for (name, factor) in [
        ("fm", OversampleFactor::Off),
        ("fm oversampled 4x", OversampleFactor::X4),
    ] {
        add(
            name,
            phrase(
                &mut {
                    let mut v = FmVoice::new();
                    v.set_oversample(factor);
                    v
                },
                |v, f| v.note_on(f),
                |v| v.note_off(),
                |v| v.process(SR),
            ),
        );
    }
    for (name, factor) in [
        ("wavetable", OversampleFactor::Off),
        ("wavetable oversampled 4x", OversampleFactor::X4),
    ] {
        add(
            name,
            phrase(
                &mut {
                    let mut v = WavetableVoice::new();
                    v.set_oversample(factor);
                    v
                },
                |v, f| v.note_on(f),
                |v| v.note_off(),
                |v| v.process(SR),
            ),
        );
    }
    for (name, factor) in [
        ("phase distortion", OversampleFactor::Off),
        ("phase distortion oversampled 4x", OversampleFactor::X4),
    ] {
        add(
            name,
            phrase(
                &mut {
                    let mut v = PhaseDistortionVoice::new();
                    v.set_oversample(factor);
                    v
                },
                |v, f| v.note_on(f),
                |v| v.note_off(),
                |v| v.process(SR),
            ),
        );
    }
    add(
        "additive",
        phrase(
            &mut AdditiveVoice::new(),
            |v, f| v.note_on(f),
            |v| v.note_off(),
            |v| v.process(SR),
        ),
    );
    add(
        "granular",
        phrase(
            &mut GranularVoice::new(),
            |v, _| v.trigger(),
            |v| v.stop(),
            |v| v.process(SR),
        ),
    );
    add(
        "karplus",
        phrase(
            &mut KarplusString::new(),
            |v, f| v.pluck(f, 0.9, SR),
            |_| {},
            |v| v.process(),
        ),
    );
    add(
        "tube",
        phrase(
            &mut Tube::new(),
            |v, f| v.note_on(f, SR),
            |v| v.note_off(),
            |v| v.process(),
        ),
    );
    add(
        "membrane",
        phrase(
            &mut Membrane::new(),
            |v, f| v.strike(f, 0.9),
            |_| {},
            |v| v.process(SR),
        ),
    );
    add(
        "drums",
        phrase(
            &mut DrumSynth::new(),
            |v, _| {
                v.trigger_kick(1.0);
                v.trigger_snare(0.8);
                v.trigger_hat(0.7, false);
            },
            |_| {},
            |v| v.process(SR),
        ),
    );
    // Drive duro sobre seno agudo: el caso donde el alias se oye.
    for (name, factor) in [
        ("drive off", OversampleFactor::Off),
        ("drive 2x", OversampleFactor::X2),
        ("drive 4x", OversampleFactor::X4),
        ("drive 8x", OversampleFactor::X8),
    ] {
        let mut drive = Drive::new();
        drive.drive = 8.0;
        drive.set_oversample(factor);
        drive.snap_params();
        let samples: Vec<f32> = (0..24_000)
            .map(|i| {
                let x = (core::f32::consts::TAU * 3_000.0 * i as f32 / SR).sin() * 0.9;
                drive.process(x, SR)
            })
            .collect();
        add(name, fingerprint(&samples));
    }
    out
}

#[test]
fn block_renders_match_golden() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/blocks.txt");
    assert_golden_cases(&cases(), path);
}
