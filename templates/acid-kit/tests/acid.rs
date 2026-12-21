//! Acid Kit suena, edita y persiste: pruebas headless de la app.

use acid_kit::export::idx;
use acid_kit::Instrument;
use sinter_kit_host::ExportableInstrument;

#[test]
fn demo_renders_acid_line() {
    let (_l, _r, stats) = acid_kit::render_demo(48_000.0);
    assert!(
        stats.peak > 0.15 && stats.peak <= 1.0,
        "pico {}",
        stats.peak
    );
    assert!(stats.rms > 0.02, "RMS {}", stats.rms);
}

#[test]
fn panel_bindings_all_exist_as_params() {
    let (panel, _theme) = acid_kit::load_panel_app().expect("panel");
    let mut bound = 0;
    for row in &panel.rows {
        for comp in row {
            if let Some(binding) = &comp.binding {
                assert!(
                    Instrument::PARAMS.iter().any(|d| d.id == binding),
                    "binding sin parámetro: {binding}"
                );
                bound += 1;
            }
        }
    }
    assert_eq!(bound, idx::COUNT);
    assert!(acid_kit::panel_svg().expect("svg").contains("<svg"));
}

#[test]
fn editing_and_state_roundtrip() {
    let mut kit = Instrument::default();
    // Editar paso 3: nota desde piano, acento y slide.
    kit.set_param(idx::EDIT_STEP, 2.0);
    kit.set_param(idx::PIANO, 0.5);
    kit.set_param(idx::ACCENT_EDIT, 1.0);
    kit.set_param(idx::SLIDE_EDIT, 1.0);
    kit.set_param(idx::STEP_GATE + 1, 1.0);
    let step = kit.engine().pattern[2];
    assert!(step.gate && step.accent && step.slide);
    assert!(kit.engine().pattern[1].gate);
    // Estado: guardar y restaurar en otra instancia.
    let state = kit.save_state();
    let mut other = Instrument::default();
    assert!(other.load_state(&state));
    assert_eq!(other.engine().pattern, kit.engine().pattern);
    assert!(!other.load_state(&[9, 9, 9]));
}

#[test]
fn pattern_bank_preset_and_randomize() {
    let mut kit = Instrument::default();
    let first = kit.engine().pattern;
    kit.set_param(idx::PATTERN, 3.0);
    assert_ne!(kit.engine().pattern, first);
    kit.set_param(idx::BANK, 2.0);
    assert_eq!(kit.engine().bank, 2);
    kit.set_param(idx::PRESET, 1.0);
    assert_eq!(kit.engine().preset.name, "Squelch");
    let before = kit.engine().pattern;
    kit.set_param(idx::RANDOMIZE, 1.0);
    assert_ne!(kit.engine().pattern, before);
}

#[test]
fn sinter_app_binds_full_acid_panel_and_persists() {
    let mut app = acid_kit::build_app(48_000.0).expect("build_app");
    assert!(app.has_capability("transport"));
    assert!(app.has_capability("ui-binding"));
    assert_eq!(app.params().len(), idx::COUNT);
    assert!(app.display_list().is_some());
    assert!((app.project().tempo.bpm() - 132.0).abs() < 1e-6);

    let saved = app.save_project_json().expect("save");
    app.load_project_json(&saved).expect("load");
    assert!(app.catalog_json().contains("\"acid-kit\""));
}
