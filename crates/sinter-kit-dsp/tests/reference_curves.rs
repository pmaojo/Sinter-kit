//! Tests de referencia: las respuestas medidas de los filtros de `sinter-kit-dsp` contra las
//! curvas documentadas de su topología (ver `sinter_kit_synth_api::measure`).

use sinter_kit_dsp::{ZdfLadder, ZdfSvf};
use sinter_kit_synth_api::measure::filter_gain_db;

const SR: f32 = 48_000.0;

/// Un SVF de 2 polos con Q = 1/√2 es un Butterworth: -3 dB en el corte, 12 dB/octava.
#[test]
fn svf_lowpass_is_butterworth_at_q_0_707() {
    let gain_at = |f: f32| {
        let mut svf = ZdfSvf::new();
        svf.set_params(1000.0, std::f32::consts::FRAC_1_SQRT_2, SR);
        filter_gain_db(|x| svf.process(x).0, f, SR)
    };
    let (pass, corner, oct1, oct2) = (
        gain_at(100.0),
        gain_at(1000.0),
        gain_at(4000.0),
        gain_at(8000.0),
    );
    assert!(pass.abs() < 0.2, "banda de paso plana: {pass} dB");
    assert!(
        (corner + 3.01).abs() < 0.3,
        "-3 dB en el corte: {corner} dB"
    );
    let slope = oct2 - oct1;
    assert!((slope + 12.0).abs() < 1.5, "12 dB/oct: {slope} dB/oct");
}

/// Subir Q levanta un pico de resonancia de ≈ Q en el corte (en dB, 20·log10 Q).
#[test]
fn svf_resonance_peak_follows_q() {
    for q in [2.0_f32, 5.0, 10.0] {
        let mut svf = ZdfSvf::new();
        svf.set_params(1000.0, q, SR);
        let g = filter_gain_db(|x| svf.process(x).0, 1000.0, SR);
        let expected = 20.0 * q.log10();
        assert!(
            (g - expected).abs() < 1.5,
            "Q {q}: {g} dB, esperado {expected} dB"
        );
    }
}

/// El ladder de 4 polos cae ≈ 24 dB por octava lejos del corte.
#[test]
fn ladder_rolls_off_24_db_per_octave() {
    let gain_at = |f: f32| {
        let mut l = ZdfLadder::new();
        // Señal pequeña para que el tanh de entrada sea lineal.
        filter_gain_db(|x| l.process_lp24(0.05 * x, 500.0, 0.0, SR) / 0.05, f, SR)
    };
    let (a, b) = (gain_at(4000.0), gain_at(8000.0));
    let slope = b - a;
    assert!(
        (slope + 24.0).abs() < 3.0,
        "24 dB/oct: {slope} dB/oct ({a}, {b})"
    );
}

/// La resonancia del ladder sube el pico cerca del corte respecto de res = 0.
#[test]
fn ladder_resonance_adds_a_peak() {
    let peak = |res: f32| {
        let mut l = ZdfLadder::new();
        filter_gain_db(
            |x| l.process_lp24(0.05 * x, 1000.0, res, SR) / 0.05,
            1000.0,
            SR,
        )
    };
    assert!(
        peak(0.8) > peak(0.0) + 6.0,
        "{} vs {}",
        peak(0.8),
        peak(0.0)
    );
}
