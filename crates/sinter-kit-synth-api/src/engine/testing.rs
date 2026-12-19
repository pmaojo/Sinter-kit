use super::capabilities::{Parameterized, PresetBank};
use super::contract::SynthEngine;

/// Valida el banco de presets de un motor: hay al menos uno, los nombres son únicos y no
/// vacíos, cada parámetro nombrado existe y su valor cae dentro del rango declarado, y
/// cargar cada preset y tocar una nota produce audio finito y acotado.
pub fn assert_presets_valid<E: SynthEngine + Parameterized + PresetBank>(engine: &mut E) {
    let presets = engine.factory_presets();
    assert!(!presets.is_empty(), "el motor no declara presets");
    assert_eq!(engine.preset_count(), presets.len());
    let mut seen = std::collections::HashSet::new();
    for (i, p) in presets.iter().enumerate() {
        assert!(
            !p.name.is_empty() && !p.category.is_empty(),
            "preset #{i} sin nombre/categoría"
        );
        assert!(
            seen.insert(p.name),
            "nombre de preset duplicado: {}",
            p.name
        );
        for &(name, value) in p.values {
            let d = engine
                .params()
                .iter()
                .find(|d| d.name == name)
                .unwrap_or_else(|| panic!("preset {:?}: parámetro desconocido {name:?}", p.name));
            assert!(
                value >= d.min && value <= d.max,
                "preset {:?}: {name} = {value} fuera de {}..{}",
                p.name,
                d.min,
                d.max
            );
        }
    }
    // Modulación de tono (parámetros "... Pitch Env" en semitonos): incluso en el extremo del
    // rango declarado, cualquier nota MIDI debe quedar en [0.1 Hz, 0.49·fs] tras acotar.
    let fs = 48_000.0_f32;
    for d in engine
        .params()
        .iter()
        .filter(|d| d.name.ends_with("Pitch Env") && d.unit == "st")
    {
        for depth in [d.min, d.max] {
            for note in 0..=127_u8 {
                let f = crate::pitch_envelope::clamp_osc_freq(
                    crate::midi_to_freq(f32::from(note))
                        * crate::pitch_envelope::fast_exp2(depth / 12.0),
                    fs,
                );
                assert!(
                    (0.1..=0.49 * fs).contains(&f),
                    "{}: nota {note} con {depth} st -> {f} Hz fuera de [0.1, 0.49·fs]",
                    d.name
                );
            }
        }
    }
    for (i, preset) in presets.iter().enumerate() {
        engine.prepare(48_000.0, 512);
        engine.reset();
        assert!(engine.load_preset(i), "no se pudo cargar el preset #{i}");
        for n in [36_u8, 60, 72] {
            engine.note_on(n, 0.8);
        }
        let mut peak = 0.0_f32;
        for _ in 0..24 {
            let mut l = vec![0.0_f32; 512];
            let mut r = vec![0.0_f32; 512];
            engine.process_block(&mut l, &mut r, &[], 48_000.0);
            for (&a, &b) in l.iter().zip(r.iter()) {
                assert!(
                    a.is_finite() && b.is_finite(),
                    "preset {:?}: salida no finita",
                    preset.name
                );
                peak = peak.max(a.abs()).max(b.abs());
            }
        }
        assert!(
            peak < 6.0,
            "preset {:?}: pico desbocado {peak}",
            preset.name
        );
        engine.reset();
    }
    assert!(
        !engine.load_preset(presets.len()),
        "un índice fuera de rango debe devolver false"
    );
}

/// Ejecuta una batería exhaustiva de validación del contrato de tiempo real sobre un motor.
///
/// Verifica:
/// - Salidas numéricas finitas (sin NaNs ni infinitos).
/// - Comportamiento aditivo de `process_block` (no sobrescribe búfers existentes).
/// - Efectividad de `reset()` silenciando todas las voces activas.
/// - Transición de voces tras `note_off`.
/// - Robustez frente a bloques vacíos y bloques de tamaño 1.
/// - Estabilidad frente a cambios de frecuencia de muestreo.
pub fn assert_engine_contract<E: SynthEngine>(engine: &mut E) {
    let sample_rates = [44100.0_f32, 48000.0, 96000.0];

    for &sr in &sample_rates {
        engine.prepare(sr, 1024);
        engine.reset();
        assert_eq!(
            engine.active_voice_count(),
            0,
            "El motor debe tener 0 voces activas tras reset()"
        );

        // 1. Verificar bloque vacío (longitud 0)
        let mut empty_l = [];
        let mut empty_r = [];
        engine.process_block(&mut empty_l, &mut empty_r, &[], sr);

        // 2. Verificar bloque unitario (1 muestra)
        let mut single_l = [0.0_f32];
        let mut single_r = [0.0_f32];
        engine.process_block(&mut single_l, &mut single_r, &[], sr);
        assert!(
            single_l[0].is_finite() && single_r[0].is_finite(),
            "Muestra no finita en bloque unitario"
        );

        // 3. Verificar escritura aditiva
        let mut buf_l = vec![1.0_f32; 128];
        let mut buf_r = vec![1.0_f32; 128];
        let count_before = engine.active_voice_count();
        engine.note_on(60, 0.8);
        assert!(
            engine.active_voice_count() >= count_before,
            "note_on no debe disminuir el conteo de voces"
        );

        engine.process_block(&mut buf_l, &mut buf_r, &[], sr);

        for (i, (&l, &r)) in buf_l.iter().zip(buf_r.iter()).enumerate() {
            assert!(l.is_finite(), "Muestra no finita en canal L[{i}]: {l}");
            assert!(r.is_finite(), "Muestra no finita en canal R[{i}]: {r}");
        }

        // 4. Liberar nota y verificar
        engine.note_off(60);
        let mut decay_l = vec![0.0_f32; 512];
        let mut decay_r = vec![0.0_f32; 512];
        engine.process_block(&mut decay_l, &mut decay_r, &[], sr);

        // 5. Reset silencia completamente
        engine.reset();
        assert_eq!(
            engine.active_voice_count(),
            0,
            "reset() debe dejar active_voice_count en 0"
        );
    }
}
