//! Tests del registro y de cada dispositivo: finito, acotado y
//! con efecto audible (no es un bypass disfrazado).

use super::*;

const SR: f32 = 48_000.0;

fn render(id: &str, tweak: &[(&str, f32)]) -> (f32, f32) {
    let mut dev = create_effect(id, SR).unwrap_or_else(|| panic!("sin registro: {id}"));
    for &(name, value) in tweak {
        assert!(dev.set_param(name, value), "{id}: parámetro {name}");
    }
    let (mut peak, mut sum_sq) = (0.0f32, 0.0f64);
    for i in 0..24_000 {
        let t = i as f32 / SR;
        // Barrido + impulso inicial: excita dinámica, tono y espacio.
        let freq = 80.0 * libm::powf(60.0, t * 2.0);
        let mut x = 0.7 * libm::sinf(2.0 * core::f32::consts::PI * freq * t);
        if i % 6000 == 0 {
            x += 0.9;
        }
        let (l, r) = dev.process((x, x * 0.8));
        assert!(l.is_finite() && r.is_finite(), "{id}: no finito en {i}");
        peak = peak.max(l.abs()).max(r.abs());
        sum_sq += f64::from(l * l + r * r) * 0.5;
    }
    (peak, (sum_sq / 24_000.0).sqrt() as f32)
}

#[test]
fn registry_has_35_unique_devices() {
    let reg = effect_registry();
    assert_eq!(reg.len(), 35);
    let mut ids: Vec<&str> = reg.iter().map(|d| d.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 35);
    for group in [
        EffectGroup::Dynamics,
        EffectGroup::Tone,
        EffectGroup::Distortion,
        EffectGroup::SpaceMod,
        EffectGroup::Utility,
    ] {
        assert!(reg.iter().any(|d| d.group == group), "{}", group.name());
    }
    for def in reg {
        assert!(
            !def.params.is_empty() && def.params.len() <= MAX_PARAMS,
            "{}",
            def.id
        );
        for p in def.params {
            assert!(
                p.min < p.max && (p.min..=p.max).contains(&p.default),
                "{}:{}",
                def.id,
                p.id
            );
        }
    }
    assert!(create_effect("no_existe", SR).is_none());
}

#[test]
fn every_device_is_finite_bounded_and_audible() {
    for def in effect_registry() {
        let (peak, rms) = render(def.id, &[]);
        assert!(peak < 4.0, "{}: pico {peak}", def.id);
        assert!(rms > 0.005, "{}: RMS {rms} (¿bypass/mudo?)", def.id);
        let mut dev = create_effect(def.id, SR).unwrap();
        let mut pts = [(0.0f32, 0.0f32); 33];
        dev.plot_points(&mut pts);
        assert!(
            pts.iter()
                .all(|&(x, y)| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)),
            "{}: plot fuera de rango",
            def.id
        );
        // process_block (forma grafo/host) con parámetros declarados.
        let params: Vec<f32> = def.params.iter().map(|p| p.default).collect();
        let (mut l, mut r) = (vec![0.5f32; 256], vec![-0.5f32; 256]);
        dev.process_block(&mut l, &mut r, &params, SR);
        assert!(l.iter().chain(&r).all(|x| x.is_finite()), "{}", def.id);
    }
}

#[test]
fn dynamics_do_their_job() {
    // Limitador: el pico no supera el techo.
    let mut lim = create_effect("limiter", SR).unwrap();
    lim.set_param("ceiling", -6.0);
    let mut peak = 0.0f32;
    for _ in 0..4800 {
        peak = peak.max(lim.process((1.0, 1.0)).0.abs());
    }
    assert!(peak <= db_to_gain(-6.0) + 1e-4, "pico {peak}");
    // Puerta: silencio bajo el umbral tras la liberación.
    let mut gate = create_effect("gate", SR).unwrap();
    let mut out = 1.0;
    for _ in 0..48_000 {
        out = gate.process((0.001, 0.001)).0;
    }
    assert!(out.abs() < 0.0001, "gate deja pasar {out}");
    // Ducker con sidechain fuerte baja el programa.
    let mut duck = create_effect("ducker", SR).unwrap();
    let mut ducked = 0.0;
    for _ in 0..4800 {
        ducked = duck.process_with_sidechain((0.5, 0.5), (1.0, 1.0)).0;
    }
    assert!(ducked < 0.2, "ducker {ducked}");
    // Compresor reduce frente a bypass (mix 0).
    let (_, rms_wet) = render("compressor", &[("threshold", -30.0), ("ratio", 10.0)]);
    let (_, rms_dry) = render("compressor", &[("mix", 0.0)]);
    assert!(rms_wet < rms_dry, "{rms_wet} !< {rms_dry}");
}

#[test]
fn tone_and_utility_do_their_job() {
    // Graphic EQ a +12 en 1 kHz amplifica un seno de 1 kHz.
    let rms_at = |id: &str, tweak: &[(&str, f32)]| {
        let mut dev = create_effect(id, SR).unwrap();
        for &(n, v) in tweak {
            dev.set_param(n, v);
        }
        let mut sum = 0.0f64;
        for i in 0..12_000 {
            let x = 0.3 * libm::sinf(2.0 * core::f32::consts::PI * 1000.0 * i as f32 / SR);
            let (l, _) = dev.process((x, x));
            if i > 6000 {
                sum += f64::from(l * l);
            }
        }
        (sum / 6000.0).sqrt()
    };
    assert!(rms_at("graphic_eq", &[("g1k", 12.0)]) > rms_at("graphic_eq", &[]) * 2.0);
    assert!(rms_at("filter", &[("cutoff", 200.0)]) < rms_at("filter", &[("cutoff", 12000.0)]));
    // Utility mono + fase: L == R.
    let mut util = create_effect("utility", SR).unwrap();
    util.set_param("mono", 1.0);
    let (l, r) = util.process((0.8, -0.2));
    assert!((l - r).abs() < 1e-6);
    // Mid/side con side a -24 dB casi mono.
    let mut ms = create_effect("mid_side", SR).unwrap();
    ms.set_param("side_gain", -24.0);
    let (l, r) = ms.process((1.0, 0.0));
    assert!((l - r).abs() < 0.1, "{l} vs {r}");
    // Binaural a +90°: el oído derecho suena más que el izquierdo.
    let mut bin = create_effect("binaural_panner", SR).unwrap();
    bin.set_param("angle", 90.0);
    let (mut pl, mut pr) = (0.0f32, 0.0f32);
    for i in 0..4800 {
        let x = 0.5 * libm::sinf(2.0 * core::f32::consts::PI * 440.0 * i as f32 / SR);
        let (l, r) = bin.process((x, x));
        pl = pl.max(l.abs());
        pr = pr.max(r.abs());
    }
    assert!(pr > pl * 1.3, "L {pl} R {pr}");
}

#[test]
fn space_echoes_and_stutter_repeat() {
    let mut delay = create_effect("delay", SR).unwrap();
    delay.set_param("time", 0.01);
    delay.set_param("mix", 1.0);
    delay.set_param("feedback", 0.0);
    let mut heard = 0.0f32;
    for i in 0..960 {
        let (l, _) = delay.process(if i == 0 { (1.0, 1.0) } else { (0.0, 0.0) });
        heard = heard.max(l.abs());
    }
    assert!(heard > 0.9);
    let (peak, rms) = render("stutter", &[("slice", 50.0), ("repeats", 8.0)]);
    assert!(peak > 0.1 && rms > 0.01);
}
