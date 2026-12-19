use super::*;

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&v| (v as f64) * (v as f64)).sum::<f64>() / x.len() as f64).sqrt()
}

/// Amplitud (módulo) del bin `k` de una DFT de `x`.
fn bin(x: &[f32], k: usize) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &v) in x.iter().enumerate() {
        let ph = 2.0 * PI * (k * i) as f64 / n;
        re += v as f64 * libm::cos(ph);
        im -= v as f64 * libm::sin(ph);
    }
    libm::sqrt(re * re + im * im) * 2.0 / n
}

fn sine(n: usize, cycles: usize, amp: f32) -> Vec<f32> {
    (0..n)
        .map(|i| amp * libm::sinf((2.0 * PI * (cycles * i) as f64 / n as f64) as f32))
        .collect()
}

#[test]
fn dc_has_unity_gain() {
    let mut os = Oversampler4x::new();
    let mut y = 0.0;
    for _ in 0..512 {
        y = os.process(0.7, |v| v);
    }
    assert!((y - 0.7).abs() < 1e-5, "{y}");
}

#[test]
fn passband_is_transparent_and_latency_is_declared() {
    // 0,1·fs y 0,3·fs: ganancia plana y retardo igual al declarado.
    for &cycles in &[200usize, 600] {
        let n = 2000;
        let input = sine(n, cycles, 0.5);
        let mut os = Oversampler2x::new();
        let out: Vec<f32> = (0..2 * n)
            .map(|i| os.process(input[i % n], |v| v))
            .collect();
        let tail = &out[n..];
        let ratio = rms(tail) / rms(&input);
        assert!(
            (ratio - 1.0).abs() < 0.002,
            "ganancia {ratio} a {cycles}/{n}"
        );
        // El retardo entero del 2× es 2K-1 = 31: la salida es la entrada retrasada.
        let d = os.latency_samples() as usize;
        assert_eq!(d, 2 * FIRST_K - 1);
        let err: f64 = (n..2 * n)
            .map(|i| (out[i] - input[(i + n - d) % n]) as f64)
            .map(|e| e * e)
            .sum::<f64>()
            .sqrt()
            / (n as f64).sqrt();
        assert!(err < 2e-3, "error de retardo {err}");
    }
}

#[test]
fn nyquist_is_rejected_by_the_decimator() {
    // Un tono a 0,4·fs_alta (0,8·fs_base, banda de rechazo) generado a la tasa alta no
    // debe llegar a la salida.
    let n = 2000;
    let mut os = Oversampler2x::new();
    let mut ph = 0.0f32;
    let out: Vec<f32> = (0..2 * n)
        .map(|_| {
            os.process(0.0, |_| {
                ph += 2.0 * core::f32::consts::PI * 0.4;
                libm::sinf(ph)
            })
        })
        .collect();
    assert!(rms(&out[n..]) < 5e-3, "{}", rms(&out[n..]));
}

#[test]
fn oversampling_cuts_alias_from_hard_clipping() {
    // Seno a 0,3·fs recortado: su 3.º armónico (0,9·fs) se pliega a 0,1·fs.
    let n = 2000;
    let (f0, alias) = (600usize, 200usize);
    let input = sine(n, f0, 1.0);
    let clip = |v: f32| v.clamp(-0.5, 0.5);

    let plain: Vec<f32> = input.iter().map(|&v| clip(v)).collect();
    let mut os = Oversampler4x::new();
    let over: Vec<f32> = (0..2 * n).map(|i| os.process(input[i % n], clip)).collect();
    let over = &over[n..];

    let fund_plain = bin(&plain, f0);
    let fund_over = bin(over, f0);
    let alias_plain = 20.0 * libm::log10(bin(&plain, alias) / fund_plain);
    let alias_over = 20.0 * libm::log10(bin(over, alias) / fund_over);
    assert!(
        alias_plain > -40.0,
        "sin sobremuestreo debería haber alias: {alias_plain}"
    );
    assert!(
        alias_over < alias_plain - 30.0,
        "{alias_over} vs {alias_plain}"
    );
    // El recorte duro no está limitado en banda: el suelo que queda es el alias de sus
    // armónicos altos (13.º y siguientes), que se pliegan dentro del propio 4×. No viene de
    // los filtros, cuyo rechazo medido en banda de paso/rechazo es > 89 dB.
    assert!(alias_over < -45.0, "{alias_over}");
}

#[test]
fn latency_is_declared_for_each_factor() {
    assert_eq!(Oversampler2x::new().latency_samples(), 31.0);
    assert_eq!(Oversampler4x::new().latency_samples(), 31.0 + 15.0 / 2.0);
    assert_eq!(
        Oversampler8x::new().latency_samples(),
        31.0 + 15.0 / 2.0 + 15.0 / 4.0
    );
    assert_eq!(Oversampler8x::new().factor(), 8);
}

#[test]
fn decimator_matches_the_oversampler_down_path() {
    // Sin pasar por el upsample: DC a ganancia 1, Nyquist de la tasa alta fuera.
    let mut d = Decimator2x::new();
    let mut y = 0.0;
    for _ in 0..64 {
        y = d.process(1.0, 1.0);
    }
    assert!((y - 1.0).abs() < 1e-5, "{y}");
    d.reset();
    for _ in 0..64 {
        y = d.process(1.0, -1.0);
    }
    assert!(y.abs() < 1e-5, "{y}");
    assert_eq!(d.latency_samples(), 15.0);
}

#[test]
fn reset_clears_state() {
    let mut os = Oversampler8x::new();
    for i in 0..200 {
        os.process((i as f32).sin(), |v| v);
    }
    os.reset();
    assert_eq!(os.process(0.0, |v| v), 0.0);
}

#[test]
fn dyn_oversampler_switches_factor_and_declares_latency() {
    let mut os = DynOversampler::default();
    assert_eq!(os.factor(), OversampleFactor::X2);
    for f in [
        OversampleFactor::Off,
        OversampleFactor::X4,
        OversampleFactor::X8,
    ] {
        assert!(os.set_factor(f));
        assert!(!os.set_factor(f));
        let mut y = 0.0;
        for _ in 0..400 {
            y = os.process(0.5, |v| v);
        }
        assert!((y - 0.5).abs() < 1e-3, "DC debe pasar con {f:?}");
        assert_eq!(os.latency_samples(), f.latency_samples());
    }
    assert_eq!(OversampleFactor::X8.multiplier(), 8);
    assert_eq!(OversampleFactor::from_u8(9), OversampleFactor::X2);
}

#[test]
fn block_api_matches_closure_api() {
    let sig: Vec<f32> = (0..300).map(|i| (i as f32 * 0.13).sin() * 0.7).collect();
    for f in [
        OversampleFactor::X2,
        OversampleFactor::X4,
        OversampleFactor::X8,
    ] {
        let mut a = DynOversampler::default();
        let mut b = DynOversampler::default();
        a.set_factor(f);
        b.set_factor(f);
        let m = f.multiplier();
        let mut hi = [0.0_f32; 8];
        for &x in &sig {
            let ya = a.process(x, |v| (v * 2.0).tanh());
            b.upsample_into(x, &mut hi[..m]);
            for v in &mut hi[..m] {
                *v = (*v * 2.0).tanh();
            }
            let yb = b.downsample_from(&hi[..m]);
            assert!((ya - yb).abs() < 1e-6, "{f:?}");
        }
    }
}

#[test]
fn align_delay_delays_by_n() {
    let mut d = AlignDelay::default();
    let out: Vec<f32> = (0..10).map(|i| d.tick(i as f32, 3)).collect();
    assert_eq!(&out[3..], &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(d.tick(9.0, 0), 9.0);
}
