//! Tests del registro de instrumentos: cobertura, presets,
//! frase audible por instrumento y superficies pad/tecla.

use super::*;

const SR: f32 = 48_000.0;

/// Frase corta: acorde/arpegio según superficie; pico y RMS.
fn phrase(inst: &mut Instrument) -> (f32, f32) {
    let (mut peak, mut sum_sq) = (0.0f32, 0.0f64);
    let notes = [45u8, 52, 57, 64];
    for (step, &note) in notes.iter().enumerate() {
        match inst.def().surface {
            Surface::Pads => {
                for pad in [0usize, 3, 1, 6] {
                    if pad % 4 == step {
                        inst.trigger_pad(pad, 0.95);
                    }
                }
                inst.trigger_pad(step * 2 % 16, 0.9);
            }
            Surface::Pad => inst.note_on(note, 0.9),
            Surface::Keyboard => {
                inst.note_on(note, 0.9);
                inst.note_on(note + 12, 0.7);
            }
        }
        for i in 0..12_000 {
            if i == 9_000 {
                inst.note_off(note);
                inst.note_off(note + 12);
            }
            let (l, r) = inst.process();
            assert!(l.is_finite() && r.is_finite(), "{}", inst.def().id);
            peak = peak.max(l.abs()).max(r.abs());
            sum_sq += f64::from(l * l + r * r) * 0.5;
        }
    }
    (peak, (sum_sq / 48_000.0).sqrt() as f32)
}

#[test]
fn registry_has_twelve_instruments_with_presets() {
    let registry = instrument_registry();
    assert_eq!(registry.len(), 12);
    let mut ids: Vec<&str> = registry.iter().map(|d| d.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 12, "ids duplicados");
    for def in registry {
        assert!(!def.params.is_empty(), "{}", def.id);
        assert!(def.params.len() <= MAX_INST_PARAMS, "{}", def.id);
        assert!(def.presets.len() >= 3, "{}: presets", def.id);
        for preset in def.presets {
            for (id, value) in preset.values {
                let idx = def
                    .param_index(id)
                    .unwrap_or_else(|| panic!("{}:{} preset {}", def.id, id, preset.name));
                let p = &def.params[idx];
                assert!(
                    (p.min..=p.max).contains(value),
                    "{}:{}={value} fuera de rango",
                    def.id,
                    id
                );
            }
        }
        assert!(create_instrument(def.id, SR).is_some());
    }
    assert!(create_instrument("no_existe", SR).is_none());
    assert_eq!(
        instrument_def("organ").unwrap().params.len(),
        14,
        "9 drawbars + percusión/click/drive/rotary/volumen"
    );
}

#[test]
fn every_instrument_sounds_with_phrase_and_presets() {
    for def in instrument_registry() {
        let mut inst = create_instrument(def.id, SR).unwrap();
        let (peak, rms) = phrase(&mut inst);
        assert!(peak > 0.05, "{}: pico {peak:.3}", def.id);
        assert!(peak <= 1.2, "{}: pico {peak:.3}", def.id);
        assert!(rms > 0.005, "{}: RMS {rms:.4}", def.id);
        // Cada preset también suena (snap sin rampa).
        for i in 0..def.presets.len() {
            assert!(inst.apply_preset(i), "{} preset {i}", def.id);
            let (peak, _) = phrase(&mut inst);
            assert!(
                peak > 0.03,
                "{} preset {}: pico {peak:.3}",
                def.id,
                def.presets[i].name
            );
        }
        assert!(!inst.apply_preset(def.presets.len()));
    }
}

#[test]
fn params_clamp_and_unknown_is_rejected() {
    let mut inst = create_instrument("poly_synth", SR).unwrap();
    assert!(inst.set_param("cutoff", 999_999.0));
    assert_eq!(inst.param("cutoff"), Some(12_000.0));
    assert!(!inst.set_param("no_existe", 1.0));
    assert_eq!(inst.param("no_existe"), None);
    inst.reset_params();
    assert_eq!(inst.param("cutoff"), Some(2_400.0));
}

#[test]
fn palm_mute_shortens_guitar_and_sampler_slices_differ() {
    let render = |id: &str, setup: &dyn Fn(&mut Instrument)| -> f32 {
        let mut inst = create_instrument(id, SR).unwrap();
        setup(&mut inst);
        inst.note_on(45, 0.95);
        let mut tail = 0.0f32;
        for i in 0..48_000 {
            let (l, _) = inst.process();
            if i > 36_000 {
                tail = tail.max(l.abs());
            }
        }
        tail
    };
    let open = render("guitar", &|_| {});
    let muted = render("guitar", &|i: &mut Instrument| {
        i.set_param("palm_mute", 1.0);
    });
    assert!(
        muted < open * 0.6,
        "palm mute {muted:.3} vs abierto {open:.3}"
    );
    // Slices distintos del sampler producen energía distinta.
    let mut energies = Vec::new();
    for slice in [0usize, 4, 8, 12] {
        let mut inst = create_instrument("sampler", SR).unwrap();
        inst.trigger_pad(slice, 1.0);
        let mut sum = 0.0f64;
        for _ in 0..12_000 {
            let (l, _) = inst.process();
            sum += f64::from(l * l);
        }
        energies.push(sum);
    }
    assert!(energies.iter().all(|e| *e > 0.0), "{energies:?}");
    assert!(
        energies.iter().max_by(|a, b| a.total_cmp(b))
            != energies.iter().min_by(|a, b| a.total_cmp(b)),
        "slices idénticos: {energies:?}"
    );
}
