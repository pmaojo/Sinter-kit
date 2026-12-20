//! Tests de la familia fields/displays: lógica, YAML+tema, gesto.

use crate::component::{Component, ComponentKind};
use crate::display::Rect;
use crate::draw_component::draw_component;
use crate::dsl::PanelBuilder;
use crate::editors::EditorDoc;
use crate::fields::{FieldDoc, FieldKind};
use crate::interactive::PanelController;
use crate::live_displays::{PadGridDoc, SpectrumDoc, TunerDoc};
use crate::theme::Theme;
use crate::value_format::ValueFormat;
use crate::waveform::{WaveformDoc, WaveformMode};
use crate::yaml::load_panel;

#[test]
fn field_variants_press_and_keys() {
    let mut slider = FieldDoc::new(FieldKind::Slider);
    slider.press(0.25);
    assert!((slider.value - 0.25).abs() < 1e-9);
    slider.key("ArrowRight", false);
    assert!(slider.value > 0.25);

    let mut choice = FieldDoc::new(FieldKind::Choice);
    choice.press(0.9);
    assert_eq!(choice.selected, 3);
    choice.key("ArrowLeft", false);
    assert_eq!(choice.selected, 2);

    let mut switch = FieldDoc::new(FieldKind::Switch);
    switch.press(0.5);
    assert!(switch.on && switch.display_text() == "On");

    let mut range = FieldDoc::new(FieldKind::Range);
    range.press(0.1);
    assert!((range.lo - 0.1).abs() < 1e-6 && range.hi > range.lo);
    range.press(0.95);
    assert!((range.hi - 0.95).abs() < 1e-6);

    let mut select = FieldDoc::new(FieldKind::Select);
    select.press(0.5);
    assert!(select.open);
    select.key("ArrowDown", false);
    select.key("Enter", false);
    assert_eq!(select.selected, 1);
    assert!(!select.open);

    let mut action = FieldDoc::new(FieldKind::Action);
    action.options = vec!["Save".into(), "Load".into()];
    action.press(0.9);
    assert_eq!(action.last_action.as_deref(), Some("Load"));
}

#[test]
fn parameter_and_text_editing() {
    let mut param = FieldDoc::new(FieldKind::Parameter);
    param.format = ValueFormat::Frequency;
    param.min = 20.0;
    param.max = 20_000.0;
    param.set_value(440.0);
    assert_eq!(param.display_text(), "440 Hz");
    param.begin_edit();
    param.editing = Some("1.2k".into());
    param.key("Enter", false);
    assert_eq!(param.value, 1200.0);
    // Scrub: arrastrar a la derecha sube.
    param.drag(1200.0, 120.0, 0.0, false);
    assert!(param.value > 1200.0);

    let mut text = FieldDoc::new(FieldKind::Text);
    text.press(0.5);
    text.key("X", false);
    text.key("Enter", false);
    assert_eq!(text.text, "UntitledX");

    let mut color = FieldDoc::new(FieldKind::Color);
    let before = color.color;
    color.press(0.95); // muestra: cicla paleta
    assert_ne!(color.color, before);
    color.begin_edit();
    color.editing = Some("#112233".into());
    color.key("Enter", false);
    assert_eq!(color.color.to_hex(), "#112233");
}

#[test]
fn live_displays_logic() {
    let mut spectrum = SpectrumDoc::new(48);
    let mut frame = vec![-80.0; 48];
    frame[20] = -6.0;
    spectrum.push_frame_db(&frame);
    let (hz, db) = spectrum.peak().unwrap();
    assert!(db == -6.0 && hz > 100.0 && hz < 5000.0);
    spectrum.push_frame_db(&[-80.0; 48]);
    assert_eq!(spectrum.peaks_db[20], -6.0); // pico retenido
    spectrum.tick(1.0);
    assert!(spectrum.peaks_db[20] < -6.0); // y cae

    let mut tuner = TunerDoc::default();
    tuner.set_freq(Some(466.16)); // A#4
    assert_eq!(tuner.note_text(), "A#4");
    assert!(tuner.cents().abs() < 2.0 && tuner.in_tune());
    tuner.set_freq(Some(445.0));
    assert!(tuner.cents() > 15.0 && !tuner.in_tune());
    tuner.set_freq(None);
    assert_eq!(tuner.note_text(), "—");

    let mut pads = PadGridDoc::default();
    pads.strike(5, 0.8); // OHH
    let choked = pads.strike(4, 0.9); // CHH corta al OHH
    assert_eq!(choked, vec![5]);
    assert!(pads.pads[4].active && !pads.pads[5].active);
    pads.key("ArrowRight");
    assert_eq!(pads.focused, 5);
}

#[test]
fn spectrogram_finds_the_tone() {
    let sr = 44_100u32;
    let samples: Vec<f32> = (0..sr)
        .map(|i| (std::f32::consts::TAU * 440.0 * i as f32 / sr as f32).sin() * 0.8)
        .collect();
    let doc = WaveformDoc::new(samples, sr);
    let grid = doc.spectrogram(0.0, 1.0, 8, 40);
    let col = &grid[4];
    let (band, level) = col
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .unwrap();
    assert!(*level > 0.7);
    // Banda log 40..22050: 440 Hz cae en la zona baja-media.
    assert!((10..=18).contains(&band), "banda {band}");
    assert!(col[38] < 0.3);
}

#[test]
fn yaml_declares_family_and_studio_dark() {
    let yaml = r##"
schema: 1
title: FIELDS
theme: studio_dark
rows:
  - - {id: cut, kind: parameter_field, label: CUTOFF, field: {value: 1200, min: 20, max: 20000, step: 10, format: frequency}}
    - {id: mix, kind: slider_field, label: MIX, field: {value: 0.4, format: percent}}
    - {id: wave, kind: choice_field, label: WAVE, field: {options: [Saw, Square], selected: 1}}
  - - {id: on, kind: switch_field, label: SYNC, field: {on: true}}
    - {id: mode, kind: select_field, label: MODE, field: {options: [A, B, C], selected: 2}}
    - {id: span, kind: range_field, label: SPAN, field: {range: [0.2, 0.8]}}
  - - {id: name, kind: text_field, label: NAME, field: {text: "Acid"}}
    - {id: tint, kind: color_field, label: TINT, field: {color: "#3366ff"}}
    - {id: go, kind: action_field, label: GO, field: {options: [Apply, Reset]}}
  - - {id: tempo, kind: value_display, label: TEMPO, field: {value: 121.5, format: tempo}}
    - {id: spec, kind: spectrum_analyzer, label: SPECTRUM, spectrum: {bands: 32, bins_db: [-10, -20, -30]}}
    - {id: tun, kind: tuner, label: TUNER, tuner: {freq_hz: 442}}
  - - {id: pads, kind: pad_grid, label: PADS, pad_grid: {cols: 4, rows: 4, choke: [0,0,0,0,1,1]}}
    - {id: wave2, kind: waveform, label: WAVE, wave: {bars: 1, mode: spectrogram}}
"##;
    let (panel, theme) = load_panel(yaml, None).unwrap();
    assert_eq!(theme.name, "studio_dark");
    let kinds: Vec<ComponentKind> = panel.rows.iter().flatten().map(|c| c.kind).collect();
    assert!(kinds.contains(&ComponentKind::ParameterField));
    assert!(kinds.contains(&ComponentKind::PadGrid));
    let tempo = panel.rows[3][0].editor.as_ref().unwrap();
    assert!(matches!(tempo, EditorDoc::Field(d) if d.display_text() == "121.5 BPM"));
    let wave = panel.rows[4][1].editor.as_ref().unwrap();
    assert!(matches!(wave, EditorDoc::Waveform(d) if d.mode == WaveformMode::Spectrogram));
    // Todo dibuja con el tema nuevo sin panicar.
    for comp in panel.rows.iter().flatten() {
        let (w, h) = comp.cell_size();
        assert!(!draw_component(&theme, Rect::new(0.0, 0.0, w, h), comp).is_empty());
    }
}

#[test]
fn dsl_and_controller_gesture() {
    let mut tempo = FieldDoc::new(FieldKind::ValueDisplay);
    tempo.format = ValueFormat::Tempo;
    tempo.min = 40.0;
    tempo.max = 240.0;
    tempo.set_value(120.0);
    let mut slider = FieldDoc::new(FieldKind::Slider);
    slider.format = ValueFormat::Percent;
    let panel = PanelBuilder::new("T")
        .theme("studio_dark")
        .row(|r| {
            r.field("mix", slider).label("MIX");
            r.field("tempo", tempo).label("TEMPO");
            r.pad_grid("pads", PadGridDoc::default()).label("PADS");
        })
        .build()
        .unwrap();
    assert_eq!(panel.theme_name, "studio_dark");
    let mut ctl = PanelController::new(panel, Theme::studio_dark());
    let rects = ctl.panel.layout();
    // Press en el slider (celda 0, campo a +8..): salta al valor.
    let cell = rects[0];
    let ev = ctl.pointer_down(cell.x + 240.0, cell.y + 30.0, 0);
    assert!(!ev.is_empty() && ev[0].value > 0.6);
    ctl.pointer_move(cell.x + 60.0, cell.y + 30.0, false);
    ctl.pointer_up();
    // Teclado sobre el slider enfocado.
    ctl.key("ArrowRight", false);
    // Pad: golpe abajo = velocity alta; choke CHH/OHH por gesto.
    let pads_cell = rects[2];
    let ohh = crate::draw_live::pad_grid_rect(pads_cell, 4, 4, 5);
    ctl.pointer_down(ohh.center().x, ohh.y + ohh.h - 4.0, 1000);
    ctl.pointer_up();
    let chh = crate::draw_live::pad_grid_rect(pads_cell, 4, 4, 4);
    let ev = ctl.pointer_down(chh.center().x, chh.y + chh.h - 4.0, 2000);
    assert!(ev[0].value > 0.8);
    ctl.pointer_up();
    // Componente suelto también dibuja.
    let comp = Component::new("t", ComponentKind::Tuner);
    assert!(!draw_component(
        &Theme::studio_dark(),
        Rect::new(0.0, 0.0, 360.0, 220.0),
        &comp
    )
    .is_empty());
}

#[test]
fn demo_panel_fields_loads_and_draws() {
    let yaml = include_str!("../../../demo/panel-fields.yaml");
    let (panel, theme) = load_panel(yaml, None).unwrap();
    assert_eq!(theme.name, "studio_dark");
    assert_eq!(panel.rows.iter().flatten().count(), 16);
    for comp in panel.rows.iter().flatten() {
        let (w, h) = comp.cell_size();
        assert!(!draw_component(&theme, Rect::new(0.0, 0.0, w, h), comp).is_empty());
    }
}
