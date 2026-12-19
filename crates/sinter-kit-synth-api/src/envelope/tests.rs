use super::*;

#[test]
fn idle_by_default_and_silent() {
    let mut env = Envelope::new();
    assert!(env.is_idle());
    let params = EnvelopeParams::default();
    assert_eq!(env.process(&params, 1.0 / 44100.0), 0.0);
}

#[test]
fn hold_stage_sustains_peak_before_decay_starts() {
    let params = EnvelopeParams::new(1.0, 5.0, 0.5, 5.0).with_hold(2.0); // 2ms de Hold
    let mut env = Envelope::new();
    env.trigger();

    let dt = 1.0 / 44100.0;
    // Tras el Attack (1ms), debe entrar en Hold y mantenerse a 1.0 durante sus 2ms,
    // sin empezar a caer todavía.
    let samples_for_attack = (44100.0 * 0.001) as usize + 1;
    for _ in 0..samples_for_attack {
        env.process(&params, dt);
    }
    assert_eq!(env.stage(), EnvelopeStage::Hold);
    for _ in 0..((44100.0 * 0.0015) as usize) {
        let v = env.process(&params, dt);
        assert_eq!(v, 1.0, "Hold debe mantener el nivel a 1.0 sin caer");
    }

    // Tras agotar el Hold, pasa a Decay y sí empieza a caer.
    for _ in 0..(44100.0 * 0.001) as usize {
        env.process(&params, dt);
    }
    assert_eq!(env.stage(), EnvelopeStage::Decay);
}

#[test]
fn zero_hold_skips_the_hold_stage_entirely() {
    let params = EnvelopeParams::new(1.0, 5.0, 0.5, 5.0); // hold_ms = 0.0 por defecto
    let mut env = Envelope::new();
    env.trigger();
    let dt = 1.0 / 44100.0;
    for _ in 0..(44100.0 * 0.001) as usize + 1 {
        env.process(&params, dt);
    }
    assert_eq!(env.stage(), EnvelopeStage::Decay);
}

#[test]
fn linear_curve_reaches_sustain_then_idle_after_release() {
    let params = EnvelopeParams::new(1.0, 1.0, 0.5, 1.0);
    let mut env = Envelope::new();
    env.trigger();

    let dt = 1.0 / 44100.0;
    let mut last = 0.0;
    for _ in 0..44100 {
        last = env.process(&params, dt);
    }
    assert!(
        (last - 0.5).abs() < 0.01,
        "debe estabilizarse en el nivel de sustain, got {last}"
    );
    assert_eq!(env.stage(), EnvelopeStage::Sustain);

    env.release();
    for _ in 0..44100 {
        last = env.process(&params, dt);
    }
    assert!(env.is_idle(), "debe volver a Idle tras agotar el release");
    assert_eq!(last, 0.0);
}

#[test]
fn analog_curve_settles_and_releases_to_idle() {
    let params = EnvelopeParams::new(1.0, 5.0, 0.4, 5.0).with_curve(EnvelopeCurve::Analog);
    let mut env = Envelope::new();
    env.trigger();

    let dt = 1.0 / 44100.0;
    for _ in 0..(44100 * 3) {
        env.process(&params, dt);
    }
    assert_eq!(env.stage(), EnvelopeStage::Sustain);

    env.release();
    let mut last = 1.0;
    for _ in 0..(44100 * 3) {
        last = env.process(&params, dt);
    }
    assert!(env.is_idle());
    assert_eq!(last, 0.0);
}

#[test]
fn kill_forces_immediate_silence() {
    let params = EnvelopeParams::default();
    let mut env = Envelope::new();
    env.trigger();
    env.process(&params, 0.01);
    env.kill();
    assert!(env.is_idle());
    assert_eq!(env.process(&params, 0.01), 0.0);
}

#[test]
fn release_before_trigger_is_a_no_op() {
    let mut env = Envelope::new();
    env.release();
    assert!(env.is_idle());
}
