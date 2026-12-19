//! Tests de los tipos de síntesis: suenan, acotados y reaccionan a
//! su parámetro definitorio.

use super::*;

const SR: f32 = 48_000.0;

fn stats(samples: &[f32]) -> (f32, f32) {
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let rms = (samples.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / samples.len() as f64)
        .sqrt() as f32;
    (peak, rms)
}

fn assert_sounds(samples: &[f32]) {
    assert!(samples.iter().all(|s| s.is_finite()));
    let (peak, rms) = stats(samples);
    assert!(peak > 0.05 && peak < 1.6, "peak {peak}");
    assert!(rms > 0.005, "rms {rms}");
}

#[test]
fn fm_sounds_and_index_changes_timbre() {
    let render = |index: f32| {
        let mut v = FmVoice::new();
        v.index = index;
        v.note_on(220.0);
        (0..SR as usize / 2)
            .map(|_| v.process(SR))
            .collect::<Vec<_>>()
    };
    let soft = render(0.2);
    let bright = render(9.0);
    assert_sounds(&soft);
    assert_sounds(&bright);
    let diff: f32 = soft.iter().zip(&bright).map(|(a, b)| (a - b).abs()).sum();
    assert!(diff > 10.0, "el índice debe cambiar el timbre: {diff}");
    for algo in [
        FmAlgorithm::Stack,
        FmAlgorithm::Pairs,
        FmAlgorithm::Parallel,
        FmAlgorithm::Additive,
    ] {
        let mut v = FmVoice::new();
        v.algorithm = algo;
        v.feedback = 0.4;
        v.note_on(330.0);
        let out: Vec<f32> = (0..12_000).map(|_| v.process(SR)).collect();
        assert_sounds(&out);
    }
}

#[test]
fn wavetable_morph_changes_waveform() {
    let table = Wavetable::procedural();
    let dark: Vec<f32> = (0..512)
        .map(|i| table.sample(0.0, i as f32 / 512.0))
        .collect();
    let bright: Vec<f32> = (0..512)
        .map(|i| table.sample(1.0, i as f32 / 512.0))
        .collect();
    let diff: f32 = dark.iter().zip(&bright).map(|(a, b)| (a - b).abs()).sum();
    assert!(diff > 5.0, "morph debe cambiar la onda: {diff}");
    let mut v = WavetableVoice::new();
    v.note_on(440.0);
    let out: Vec<f32> = (0..24_000)
        .map(|i| {
            v.position = i as f32 / 24_000.0;
            v.process(SR)
        })
        .collect();
    assert_sounds(&out);
}

#[test]
fn additive_presets_and_inharmonicity() {
    let mut v = AdditiveVoice::new();
    v.preset_odd();
    v.note_on(196.0);
    let odd: Vec<f32> = (0..24_000).map(|_| v.process(SR)).collect();
    assert_sounds(&odd);
    v.preset_harmonic(0.7);
    v.inharmonicity = 0.0004;
    v.note_on(196.0);
    let stretched: Vec<f32> = (0..24_000).map(|_| v.process(SR)).collect();
    assert_sounds(&stretched);
}

#[test]
fn granular_density_controls_output() {
    let mut v = GranularVoice::new();
    v.trigger();
    let out: Vec<f32> = (0..SR as usize).map(|_| v.process(SR)).collect();
    assert_sounds(&out);
    v.density = 0.0;
    let tail: Vec<f32> = (0..SR as usize).map(|_| v.process(SR)).collect();
    let (_, rms) = stats(&tail[tail.len() / 2..]);
    assert!(rms < 0.001, "sin densidad los granos se agotan: {rms}");
}

#[test]
fn karplus_decays_at_pitch() {
    let mut s = KarplusString::new();
    s.pluck(220.0, 0.9, SR);
    let out: Vec<f32> = (0..SR as usize).map(|_| s.process()).collect();
    assert_sounds(&out);
    let (_, early) = stats(&out[..4_800]);
    let (_, late) = stats(&out[out.len() - 4_800..]);
    assert!(late < early, "debe decaer: {early} -> {late}");
    // Cruces por cero ≈ 2·f en la primera mitad.
    let half = &out[..SR as usize / 2];
    let crossings = half
        .windows(2)
        .filter(|w| w[0] <= 0.0 && w[1] > 0.0)
        .count();
    assert!(
        (90..=130).contains(&crossings),
        "cruces {crossings} para 220 Hz"
    );
}

#[test]
fn tube_and_membrane_sound() {
    let mut tube = Tube::new();
    tube.note_on(261.6, SR);
    let out: Vec<f32> = (0..SR as usize).map(|_| tube.process()).collect();
    assert_sounds(&out);
    tube.note_off();
    let tail: Vec<f32> = (0..SR as usize).map(|_| tube.process()).collect();
    let (_, rms) = stats(&tail[tail.len() / 2..]);
    assert!(rms < 0.05, "el tubo se apaga: {rms}");

    let mut mem = Membrane::new();
    mem.strike(98.0, 1.0);
    let out: Vec<f32> = (0..SR as usize).map(|_| mem.process(SR)).collect();
    assert_sounds(&out);
    let (_, late) = stats(&out[out.len() - 4_800..]);
    assert!(late < 0.02, "la membrana decae: {late}");
}

#[test]
fn drums_hit_and_decay() {
    let mut d = DrumSynth::new();
    d.trigger_kick(1.0);
    d.trigger_hat(0.8, false);
    let first: Vec<f32> = (0..12_000).map(|_| d.process(SR)).collect();
    assert_sounds(&first);
    d.trigger_snare(1.0);
    d.trigger_hat(0.8, true);
    let second: Vec<f32> = (0..24_000).map(|_| d.process(SR)).collect();
    assert_sounds(&second);
    let tail: Vec<f32> = (0..2 * SR as usize).map(|_| d.process(SR)).collect();
    let (_, rms) = stats(&tail[tail.len() / 2..]);
    assert!(rms < 0.005, "la batería se apaga: {rms}");
}

#[test]
fn phase_distortion_amount_changes_timbre() {
    let render = |amount: f32| {
        let mut v = PhaseDistortionVoice::new();
        v.amount = amount;
        v.note_on(220.0);
        (0..24_000).map(|_| v.process(SR)).collect::<Vec<_>>()
    };
    let pure = render(0.0);
    let warped = render(1.0);
    assert_sounds(&pure);
    assert_sounds(&warped);
    let diff: f32 = pure.iter().zip(&warped).map(|(a, b)| (a - b).abs()).sum();
    assert!(diff > 20.0, "amount debe deformar: {diff}");
}

#[test]
fn drift_detunes_only_when_amount_raised() {
    let render = |amount: f32, voice_id: usize| {
        let mut v = SynthVoice::new(Wave::Saw);
        v.set_voice_id(voice_id);
        v.drift_amount = amount;
        v.osc.freq = 440.0;
        v.snap_params();
        (0..24_000).map(|_| v.process(SR)).collect::<Vec<_>>()
    };
    // Sin drift, la identidad de voz no cambia ni una muestra.
    assert_eq!(render(0.0, 1), render(0.0, 7));
    // Con drift, cada voz desafina a su manera pero sigue sonando acotada.
    let a = render(1.0, 1);
    let b = render(1.0, 7);
    assert_sounds(&a);
    let diff: f32 = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum();
    assert!(diff > 1.0, "drift por voz debe diferir: {diff}");
}

#[test]
fn parameter_moves_smooth_and_snap_is_immediate() {
    // Salto de gain con la nota sonando: suavizado = sin escalón brusco.
    let max_delta = |snap: bool| {
        let mut v = FmVoice::new();
        v.gain = 0.0;
        v.note_on(440.0);
        for _ in 0..4_800 {
            v.process(SR);
        }
        v.gain = 1.0;
        if snap {
            v.snap_params();
        }
        let mut prev = v.process(SR);
        let mut worst = 0.0f32;
        for _ in 0..4_800 {
            let y = v.process(SR);
            worst = worst.max((y - prev).abs());
            prev = y;
        }
        worst
    };
    let smoothed = max_delta(false);
    let snapped = max_delta(true);
    assert!(
        smoothed < snapped * 0.7,
        "suavizado {smoothed} debe recortar el escalón de snap {snapped}"
    );
}

#[test]
fn oversampled_voices_sound_and_declare_latency() {
    for factor in [
        crate::OversampleFactor::X2,
        crate::OversampleFactor::X4,
        crate::OversampleFactor::X8,
    ] {
        let mut v = FmVoice::new();
        v.set_oversample(factor);
        assert_eq!(v.latency_samples(), factor.latency_samples());
        v.note_on(880.0);
        let out: Vec<f32> = (0..24_000).map(|_| v.process(SR)).collect();
        assert_sounds(&out);
    }
    let drive = Drive::new();
    assert_eq!(drive.oversample(), crate::OversampleFactor::X2);
    assert_eq!(drive.latency_samples(), 31);
}
