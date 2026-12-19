use sinter_kit_nam::NamAmp;

fn di(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let t = i as f32 / 48_000.0;
            0.5 * (-(t * 4.0).fract() * 18.0).exp() * (2.0 * std::f32::consts::PI * 82.4 * t).sin()
        })
        .collect()
}

#[test]
fn lstm_sintetico_suena_y_bypass_no_toca() {
    // hidden=2: W(8x3) b(8) h0(2) c0(2) head(2) bias(1)
    let mut w = vec![0.1f32; 24 + 8 + 2 + 2];
    w.extend([0.5, -0.5, 0.01]);
    let json = format!(
        r#"{{"architecture":"LSTM","config":{{"num_layers":1,"hidden_size":2}},"weights":{w:?},"sample_rate":48000}}"#
    );
    let mut amp = NamAmp::from_json(&json, 1.0).unwrap();
    let mut buf = di(4096);
    let original = buf.clone();
    amp.set_bypass(true);
    amp.process_in_place(&mut buf);
    assert_eq!(buf, original);
    amp.set_bypass(false);
    amp.process_in_place(&mut buf);
    assert!(buf.iter().all(|s| s.is_finite()));
    assert!(buf.iter().any(|s| s.abs() > 1e-4));
}

#[test]
fn arquitectura_no_soportada_error_claro() {
    let err = NamAmp::from_json(
        r#"{"architecture":"ConvNet","config":{},"weights":[]}"#,
        1.0,
    );
    assert!(err.is_err());
}

#[test]
fn modelos_locales_renderizan_si_existen() {
    // Modelos reales opcionales: SINTER_KIT_NAM_DIR apunta a una carpeta
    // con egipt_output.nam y 6505/Boosted-6505+-A2-Chugs-FullRig.nam.
    // Sin la variable (CI, clon público) el test se salta.
    let Ok(dir) = std::env::var("SINTER_KIT_NAM_DIR") else {
        return;
    };
    for (path, quality) in [
        (format!("{dir}/egipt_output.nam"), 1.0),
        (
            format!("{dir}/6505/Boosted-6505+-A2-Chugs-FullRig.nam"),
            0.0,
        ),
        (
            format!("{dir}/6505/Boosted-6505+-A2-Chugs-FullRig.nam"),
            1.0,
        ),
    ] {
        if !std::path::Path::new(&path).exists() {
            continue;
        }
        let mut amp = NamAmp::from_path(std::path::Path::new(&path), quality).unwrap();
        let mut buf = di(48_000);
        let start = std::time::Instant::now();
        for block in buf.chunks_mut(128) {
            amp.process_in_place(block);
        }
        let us = start.elapsed().as_secs_f64() * 1e6 / (buf.len() / 128) as f64;
        let peak = buf.iter().fold(0.0f32, |a, s| a.max(s.abs()));
        let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
        println!("{path} q={quality}: pico {peak:.3} RMS {rms:.3} {us:.1} µs/bloque128");
        assert!(buf.iter().all(|s| s.is_finite()), "{path}");
        assert!(peak > 0.01 && peak < 4.0, "{path} pico {peak}");
    }
}

#[test]
fn referencia_egipt_correlaciona() {
    let Ok(dir) = std::env::var("SINTER_KIT_NAM_DIR") else {
        return;
    };
    let read = |name: &str| -> Vec<f32> {
        let bytes = std::fs::read(format!("{dir}/{name}")).unwrap();
        bytes[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .take(480_000)
            .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
            .collect()
    };
    if !std::path::Path::new(&format!("{dir}/egipt_input.wav")).exists() {
        return;
    }
    let mut buf = read("egipt_input.wav");
    let target = read("egipt_output.wav");
    let mut amp = NamAmp::from_path(
        std::path::Path::new(&format!("{dir}/egipt_output.nam")),
        1.0,
    )
    .unwrap();
    for block in buf.chunks_mut(128) {
        amp.process_in_place(block);
    }
    let skip = 48_000;
    let (mut dot, mut a, mut b) = (0.0f64, 0.0f64, 0.0f64);
    for i in skip..buf.len() {
        dot += f64::from(buf[i]) * f64::from(target[i]);
        a += f64::from(buf[i]).powi(2);
        b += f64::from(target[i]).powi(2);
    }
    let corr = dot / (a.sqrt() * b.sqrt());
    println!("correlación con referencia EG-IPT: {corr:.4}");
    assert!(corr > 0.85, "correlación {corr}");
}
