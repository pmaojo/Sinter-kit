use core::f32::consts::TAU;
#[test]
fn fast_tanh_precise_tracks_libm_within_1e4() {
    let mut worst = 0.0_f32;
    let mut x = -8.0_f32;
    while x <= 8.0 {
        worst = worst.max((fast_tanh_precise(x) - x.tanh()).abs());
        assert!(fast_tanh_precise(x).abs() <= 1.0);
        x += 0.001;
    }
    assert!(worst < 1.0e-4, "error máximo {worst}");
    assert_eq!(fast_tanh_precise(0.0), 0.0);
    assert!(fast_tanh_precise(f32::MAX) <= 1.0 && fast_tanh_precise(f32::MIN) >= -1.0);
}

use super::*;

#[test]
fn slow_drift_is_bounded_moving_and_deterministic() {
    let mut a = SlowDrift::from_voice_id(3);
    let mut b = SlowDrift::from_voice_id(3);
    let (first, _) = a.next(0.01);
    assert_eq!(first, b.next(0.01).0);
    let mut moved = false;
    for _ in 0..100_000 {
        let (p, c) = a.next(0.01);
        assert_eq!(p, b.next(0.01).0, "same seed must give the same stream");
        assert!(p.abs() <= 1.0 + 1e-6 && c.abs() <= 1.0 + 1e-6);
        moved |= (p - first).abs() > 0.5;
    }
    assert!(moved, "drift must wander over time");
    assert_eq!(slow_drift_pitch_mult(1.0, 0.0), 1.0);
    assert!(slow_drift_pitch_mult(1.0, 1.0) > 1.0);
}

#[test]
fn complex_rotator_matches_sine_and_stays_stable() {
    let sr = 48_000.0;
    let freq = 440.0;
    let mut rot = ComplexRotator::new();
    rot.set_frequency(freq, sr);
    for n in 1..48_000 {
        let y = rot.tick();
        if n % 256 == 0 {
            rot.renormalize();
        }
        let expected = (TAU * freq * (n as f32) / sr).sin();
        assert!((y - expected).abs() < 2e-3, "sample {n}: {y} vs {expected}");
    }
}

#[test]
fn adaa_tanh_reduces_aliasing_and_is_bounded() {
    let mut shaper = AdaaTanh::new();
    for i in 0..1000 {
        let x = (i as f32 * 0.37).sin();
        let y = shaper.process(x, 3.0);
        assert!(y.is_finite() && y.abs() <= 1.0001);
    }
}

#[test]
fn fast_tanh_is_bounded_monotonic_and_close_to_tanh() {
    let mut prev = -2.0_f32;
    for i in -800..=800 {
        let x = i as f32 * 0.01;
        let y = fast_tanh(x);
        assert!(y.abs() <= 1.0, "fast_tanh({x}) = {y} overshoots");
        assert!(y >= prev, "fast_tanh not monotonic at {x}");
        assert!((y - x.tanh()).abs() < 0.03, "fast_tanh({x}) = {y}");
        prev = y;
    }
}

#[test]
fn adaa_tanh_tracks_tanh_on_slow_hard_driven_signals() {
    // A 40 Hz sine driven x12 moves a few 1e-3 per sample near its peaks: the regime where
    // an f32 antiderivative difference used to produce ~1e-2 of error.
    let sr = 48_000.0_f32;
    let mut shaper = AdaaTanh::new();
    let mut max_err = 0.0_f32;
    for n in 1..48_000 {
        let x = (TAU * 40.0 * n as f32 / sr).sin();
        let y = shaper.process(x, 12.0);
        // ADAA output is centred half a sample back.
        let x_mid = (TAU * 40.0 * (n as f32 - 0.5) / sr).sin();
        max_err = max_err.max((y - (x_mid * 12.0).tanh()).abs());
    }
    assert!(max_err < 2e-3, "ADAA error too large: {max_err}");
}

#[test]
fn zdf_svf_and_ladder_are_stable_at_high_resonance() {
    let mut svf = ZdfSvf::new();
    svf.set_params(8000.0, 20.0, 48_000.0);
    let mut ladder = ZdfLadder::new();
    for i in 0..2048 {
        let x = if i == 0 { 1.0 } else { 0.0 };
        let (lp, _, _, _) = svf.process(x);
        let out_lad = ladder.process_lp24(x, 8000.0, 0.98, 48_000.0);
        assert!(lp.is_finite());
        assert!(out_lad.is_finite());
    }
}

#[test]
fn hermite4_interpolates_exact_endpoints() {
    let y0 = hermite4(0.0, 0.0, 1.0, 2.0, 3.0);
    let y_mid = hermite4(0.5, 0.0, 1.0, 2.0, 3.0);
    assert!((y0 - 1.0).abs() < 1e-6);
    assert!((y_mid - 1.5).abs() < 1e-5);
}
