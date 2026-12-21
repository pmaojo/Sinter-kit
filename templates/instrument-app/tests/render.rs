//! La plantilla suena y su panel carga: prueba headless del SDK.

#[test]
fn phrase_renders_audible_signal() {
    let (_l, _r, stats) = instrument_app::render_phrase(48_000.0).expect("render");
    assert!(stats.peak > 0.1, "pico demasiado bajo: {}", stats.peak);
    assert!(stats.peak <= 1.0, "pico fuera de rango: {}", stats.peak);
    assert!(stats.rms > 0.01, "RMS demasiado bajo: {}", stats.rms);
}

#[test]
fn panel_bindings_match_synth() {
    let (panel, _theme) = instrument_app::load_template_panel().expect("panel");
    let mut synth = instrument_app::synth::MonoSynth::new(Default::default());
    let mut bound = 0;
    for row in &panel.rows {
        for comp in row {
            if let Some(binding) = &comp.binding {
                assert!(synth.set_binding(binding, comp.value), "binding {binding}");
                bound += 1;
            }
        }
    }
    assert_eq!(bound, 3);
    assert!(instrument_app::panel_svg().expect("svg").contains("<svg"));
}

#[test]
fn sinter_app_exposes_catalog_and_bindings() {
    let app = instrument_app::build_app(48_000.0).expect("build_app");
    assert!(app.has_capability("audio-engine"));
    assert!(app.has_capability("ui-binding"));
    assert_eq!(app.params().len(), 3);
    let catalog = app.catalog_json();
    assert!(catalog.contains("\"mono\""));
    assert!(catalog.contains("\"filter.cutoff\""));
}
