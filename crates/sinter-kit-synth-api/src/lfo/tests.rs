use super::*;

#[test]
fn phase_wraps_around_unit_circle() {
    let mut lfo = Lfo::new(LfoWaveform::Sawtooth, 1.0);
    for _ in 0..10 {
        lfo.process(0.3);
    }
    assert!((0.0..1.0).contains(&lfo.phase()));
}

#[test]
fn sine_output_is_bounded_and_bipolar() {
    let mut lfo = Lfo::new(LfoWaveform::Sine, 3.0);
    let dt = 1.0 / 44100.0;
    let mut min = f32::MAX;
    let mut max = f32::MIN;
    for _ in 0..44100 {
        let v = lfo.process(dt);
        min = min.min(v);
        max = max.max(v);
    }
    assert!((-1.0..-0.9).contains(&min));
    assert!(max > 0.9 && max <= 1.0);
}

#[test]
fn square_wave_alternates_between_extremes() {
    let mut lfo = Lfo::new(LfoWaveform::Square, 1.0);
    assert_eq!(lfo.process(0.1), 1.0);
    assert_eq!(lfo.process(0.5), -1.0);
}

#[test]
fn unipolar_output_stays_in_zero_one_range() {
    let mut lfo = Lfo::new(LfoWaveform::Triangle, 7.0);
    let dt = 1.0 / 44100.0;
    for _ in 0..44100 {
        let v = lfo.process_unipolar(dt);
        assert!((0.0..=1.0).contains(&v));
    }
}

#[test]
fn reset_phase_returns_to_zero() {
    let mut lfo = Lfo::new(LfoWaveform::Sawtooth, 5.0);
    lfo.process(0.1);
    assert!(lfo.phase() > 0.0);
    lfo.reset_phase();
    assert_eq!(lfo.phase(), 0.0);
}

#[test]
fn poly_lfo_delay_and_fade_in() {
    let mut lfo = PolyLfo::new(ExtendedLfoWaveform::Square, 10.0, 1);
    lfo.delay_ms = 100.0;
    lfo.fade_in_ms = 100.0;
    lfo.note_on();
    let dt = 0.001;
    let mut early = 0.0_f32;
    for _ in 0..90 {
        early = early.max(lfo.process(dt).abs());
    }
    assert_eq!(early, 0.0, "durante el delay no hay modulación");
    let mut late = 0.0_f32;
    for _ in 0..300 {
        late = late.max(lfo.process(dt).abs());
    }
    assert!(late > 0.99, "tras el fade vuelve a profundidad completa");
}

#[test]
fn poly_lfo_retrigger_resets_phase_but_free_run_does_not() {
    let mut a = PolyLfo::new(ExtendedLfoWaveform::SawUp, 3.0, 1);
    a.trigger_mode = LfoTriggerMode::KeyRetrigger;
    let mut b = PolyLfo::new(ExtendedLfoWaveform::SawUp, 3.0, 1);
    for _ in 0..100 {
        a.process(0.01);
        b.process(0.01);
    }
    a.note_on();
    b.note_on();
    assert_eq!(a.phase(), 0.0);
    assert!(b.phase() > 0.0);
}

#[test]
fn poly_lfo_sample_and_hold_is_stepped_and_bounded() {
    let mut lfo = PolyLfo::new(ExtendedLfoWaveform::SampleAndHold, 2.0, 99);
    lfo.note_on();
    let dt = 1.0 / 1000.0;
    let mut changes = 0;
    let mut prev = lfo.process(dt);
    for _ in 0..4000 {
        let v = lfo.process(dt);
        assert!((-1.0..=1.0).contains(&v));
        if (v - prev).abs() > 1e-9 {
            changes += 1;
        }
        prev = v;
    }
    // 2 Hz durante 4 s => ~8 saltos; entre ciclos el valor es constante.
    assert!((6..=10).contains(&changes), "saltos: {changes}");
}

#[test]
fn poly_lfo_smooth_random_stays_bounded_and_one_shot_ends() {
    let mut s = PolyLfo::new(ExtendedLfoWaveform::SmoothRandom, 5.0, 7);
    s.note_on();
    for _ in 0..20_000 {
        assert!(s.process(1.0 / 1000.0).abs() <= 1.0);
    }
    let mut o = PolyLfo::new(ExtendedLfoWaveform::SawUp, 10.0, 1);
    o.trigger_mode = LfoTriggerMode::OneShot;
    o.note_on();
    for _ in 0..300 {
        o.process(0.001);
    }
    assert!(o.is_finished());
    assert_eq!(o.process(0.001), 0.0);
    o.note_on();
    assert!(!o.is_finished());
}
