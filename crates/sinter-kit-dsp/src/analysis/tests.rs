use super::*;

const SR: f32 = 48_000.0;

fn sine(freq: f32, amp: f32, seconds: f32) -> Vec<f32> {
    let n = (SR * seconds) as usize;
    (0..n)
        .map(|i| amp * (core::f32::consts::TAU * freq * i as f32 / SR).sin())
        .collect()
}

/// Deterministic white noise in -1..1 (xorshift), so the tests do not need `rand`.
fn noise(seconds: f32, seed: u32) -> Vec<f32> {
    let mut s = seed.max(1);
    (0..(SR * seconds) as usize)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s as f32 / u32::MAX as f32) * 2.0 - 1.0
        })
        .collect()
}

#[test]
fn ebu_tech_3341_case_1_reads_minus_23_lufs() {
    // Stereo 1 kHz sine at -23 dBFS for 20 s: integrated, momentary and short-term all
    // read -23.0 ± 0.1 LUFS.
    let amp = 10f32.powf(-23.0 / 20.0);
    let s = sine(1000.0, amp, 20.0);
    let l = loudness(&s, &s, SR);
    for (what, v) in [
        ("integrated", l.integrated_lufs),
        ("momentary max", l.momentary_max_lufs),
        ("short-term", l.short_term_lufs),
    ] {
        let v = v.expect(what);
        assert!((v + 23.0).abs() < 0.1, "{what}: {v}");
    }
    assert!(l.range_lu.expect("lra") < 0.5, "steady tone has no range");
}

#[test]
fn loudness_is_sample_rate_independent() {
    let at = |sr: f32| {
        let n = (sr * 5.0) as usize;
        let s: Vec<f32> = (0..n)
            .map(|i| 0.1 * (core::f32::consts::TAU * 100.0 * i as f32 / sr).sin())
            .collect();
        loudness(&s, &s, sr).integrated_lufs.unwrap()
    };
    let a = at(44_100.0);
    let b = at(48_000.0);
    let c = at(96_000.0);
    assert!((a - b).abs() < 0.05 && (b - c).abs() < 0.05, "{a} {b} {c}");
}

#[test]
fn silence_is_gated_out() {
    let z = vec![0.0f32; SR as usize * 4];
    let l = loudness(&z, &z, SR);
    assert_eq!(l.integrated_lufs, None);
    assert_eq!(l.range_lu, None);
}

#[test]
fn relative_gates_differ_for_integrated_and_range() {
    // 5 s at -20 dBFS then 5 s at -35 dBFS. The quiet half is 15 LU down: under the
    // -10 LU gate of the integrated value (so it reads like the loud half) but above the
    // -20 LU gate of the loudness range (so LRA spans the step).
    let mut s = sine(1000.0, 10f32.powf(-20.0 / 20.0), 5.0);
    s.extend(sine(1000.0, 10f32.powf(-35.0 / 20.0), 5.0));
    let l = loudness(&s, &s, SR);
    let i = l.integrated_lufs.unwrap();
    assert!((i + 20.0).abs() < 0.3, "{i}");
    let lra = l.range_lu.unwrap();
    assert!((lra - 15.0).abs() < 1.0, "{lra}");
}

#[test]
fn sine_lands_in_its_band_at_its_level() {
    let s = sine(1000.0, 0.5, 2.0);
    let sp = spectrum(&s, &s, SR).unwrap();
    let mid = sp.mix_bands.iter().find(|b| b.name == "mid").unwrap();
    assert!((mid.level_db - amp_db(0.5)).abs() < 0.3, "{mid:?}");
    assert!(mid.share_pct > 99.0, "{mid:?}");
    let oct = sp.octave_bands.iter().find(|b| b.name == "1k").unwrap();
    assert!((oct.level_db - amp_db(0.5)).abs() < 0.3, "{oct:?}");
    assert!((sp.centroid_hz - 1000.0).abs() < 30.0, "{}", sp.centroid_hz);
}

#[test]
fn low_tone_is_warmer_than_high_tone() {
    let low = sine(150.0, 0.5, 1.0);
    let high = sine(5000.0, 0.5, 1.0);
    let mut mix_low: Vec<f32> = low.clone();
    let mut mix_high: Vec<f32> = high.clone();
    // Add a little of the other so both have two octave points for the tilt fit.
    for i in 0..low.len() {
        mix_low[i] += 0.05 * high[i];
        mix_high[i] += 0.05 * low[i];
    }
    let a = spectrum(&mix_low, &mix_low, SR).unwrap();
    let b = spectrum(&mix_high, &mix_high, SR).unwrap();
    assert!(a.centroid_hz < b.centroid_hz);
    assert!(a.tilt_db_per_octave < 0.0 && b.tilt_db_per_octave > 0.0);
    assert!(a.rolloff_hz < b.rolloff_hz);
}

#[test]
fn white_noise_tilts_up_about_3_db_per_octave() {
    let n = noise(4.0, 7);
    let sp = spectrum(&n, &n, SR).unwrap();
    // The 31.5 Hz octave holds only a few FFT bins, so allow some slack.
    assert!(
        (sp.tilt_db_per_octave - 3.0).abs() < 0.6,
        "{}",
        sp.tilt_db_per_octave
    );
    let total: f64 = sp.mix_bands.iter().map(|b| b.share_pct).sum();
    assert!(
        (total - 100.0).abs() < 1.0,
        "mix bands cover 20 Hz..20 kHz: {total}"
    );
}

#[test]
fn too_short_for_a_frame_has_no_spectrum() {
    let s = vec![0.1f32; FFT_SIZE - 1];
    assert!(spectrum(&s, &s, SR).is_none());
}

#[test]
fn true_peak_sees_the_peak_between_samples() {
    // fs/4 sampled at 45°: every sample sits at ±0.707 but the waveform reaches ±1.
    let s: Vec<f32> = (0..4800)
        .map(|i| (core::f32::consts::FRAC_PI_2 * i as f32 + core::f32::consts::FRAC_PI_4).sin())
        .collect();
    let sample_peak = levels(&s, &s).peak_dbfs;
    let tp = true_peak_dbtp(&s, &s);
    assert!((sample_peak + 3.01).abs() < 0.05, "{sample_peak}");
    assert!(tp.abs() < 0.3, "true peak {tp}");
}

#[test]
fn true_peak_matches_sample_peak_for_slow_signals() {
    let s = sine(100.0, 0.5, 0.5);
    let tp = true_peak_dbtp(&s, &s);
    assert!((tp - amp_db(0.5)).abs() < 0.05, "{tp}");
    assert!(true_peak_dbtp(&[0.0; 64], &[0.0; 64]) <= FLOOR_DB);
}

#[test]
fn stereo_image_of_mono_wide_and_inverted() {
    let a = noise(1.0, 3);
    let b = noise(1.0, 11);
    let inv: Vec<f32> = a.iter().map(|x| -x).collect();
    let mono = levels(&a, &a);
    assert!((mono.correlation - 1.0).abs() < 1e-9);
    assert!(mono.side_to_mid_db <= FLOOR_DB);
    let wide = levels(&a, &b);
    assert!(wide.correlation.abs() < 0.1, "{}", wide.correlation);
    assert!(wide.side_to_mid_db.abs() < 1.0, "{}", wide.side_to_mid_db);
    let out = levels(&a, &inv);
    assert!((out.correlation + 1.0).abs() < 1e-9);
}

#[test]
fn sine_crest_is_3_db_and_peak_matches_amplitude() {
    let s = sine(440.0, 0.25, 1.0);
    let lv = levels(&s, &s);
    assert!((lv.peak_dbfs - amp_db(0.25)).abs() < 0.05);
    assert!((lv.rms_dbfs - (amp_db(0.25) - 3.01)).abs() < 0.05);
    assert!((lv.crest_db - 3.01).abs() < 0.05);
}
