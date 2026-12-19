use super::*;
use crate::component::{Component, ComponentKind};
use crate::draw_transport::transport_zones;
use crate::editors::EditorDoc;
use crate::interactive::PanelController;
use crate::panel::Panel;
use crate::theme::Theme;

#[test]
fn play_stop_record_and_armed_blink() {
    let mut doc = TransportBarDoc::new(120.0);
    // Record en parado arma sin arrancar y parpadea con tick.
    doc.press_record();
    assert!(doc.record_armed && doc.blink_on);
    assert_eq!(doc.state(), TransportState::Stopped);
    doc.tick(0.5);
    assert!(!doc.blink_on, "fase apagada del parpadeo");
    doc.tick(0.5);
    assert!(doc.blink_on);
    // Play armado entra grabando; record hace punch-out; stop conserva
    // posición y el segundo stop vuelve al inicio (lógica).
    doc.press_play();
    assert_eq!(doc.state(), TransportState::Recording);
    doc.tick(1.0);
    assert!((doc.transport.position_beats() - 2.0).abs() < 1e-9);
    doc.press_record();
    assert_eq!(doc.state(), TransportState::Playing);
    doc.press_record();
    assert_eq!(doc.state(), TransportState::Recording, "punch-in");
    doc.press_stop();
    assert_eq!(doc.state(), TransportState::Stopped);
    assert!(doc.transport.position_beats() > 0.0);
    doc.press_stop();
    assert_eq!(doc.transport.position_beats(), 0.0);
    // Desarmar en parado.
    doc.press_record();
    assert!(!doc.record_armed && !doc.blink_on);
    doc.press_play();
    assert_eq!(doc.state(), TransportState::Playing);
}

#[test]
fn tap_tempo_drag_clamp_and_nudge() {
    let mut doc = TransportBarDoc::new(120.0);
    assert_eq!(doc.tap_tempo(0.0), None);
    assert!((doc.tap_tempo(0.5).unwrap() - 120.0).abs() < 1e-9);
    assert!((doc.tap_tempo(0.9).unwrap() - 133.3).abs() < 0.1);
    assert_eq!(doc.bpm_text(), "133.3");
    // Arrastre: 40 px arriba = +20 BPM; fino = +2; clamp de Tempo.
    doc.drag_bpm(120.0, 40.0, false);
    assert_eq!(doc.bpm(), 140.0);
    doc.drag_bpm(120.0, 40.0, true);
    assert_eq!(doc.bpm(), 122.0);
    doc.drag_bpm(120.0, 100_000.0, false);
    assert_eq!(doc.bpm(), Tempo::MAX_BPM);
    doc.drag_bpm(120.0, -100_000.0, false);
    assert_eq!(doc.bpm(), Tempo::MIN_BPM);
    doc.nudge_bpm(1.0);
    assert_eq!(doc.bpm(), 21.0);
    doc.press(TransportControl::BpmDown, 0.0);
    assert_eq!(doc.bpm(), 20.0);
}

#[test]
fn segmented_exclusive_metronome_and_position_text() {
    let mut doc = TransportBarDoc::new(124.0);
    assert_eq!(doc.quantize, Quantize::Sixteenth);
    assert!(doc.select_quantize(0));
    assert_eq!(doc.quantize, Quantize::Quarter);
    assert!(doc.select_quantize(3));
    assert_eq!(doc.quantize, Quantize::ThirtySecond);
    assert_eq!(doc.quantize.beats(), 0.125);
    assert!(!doc.select_quantize(4), "índice fuera: no cambia");
    assert_eq!(doc.quantize, Quantize::ThirtySecond);
    assert_eq!(Quantize::from_name("1/8"), Some(Quantize::Eighth));
    assert!(!doc.metronome);
    doc.toggle_metronome();
    assert!(doc.metronome);
    // 18,5 beats en 4/4 = compás 5, tiempo 3, semicorchea 3.
    doc.transport.set_position_beats(18.5);
    assert_eq!(doc.position_text(), "005.3.3");
    assert_eq!(doc.signature_text(), "4/4");
    doc.signature = TimeSignature::new(3, 4);
    assert_eq!(doc.position_text(), "007.1.3");
    assert_eq!(doc.bpm_text(), "124");
}

#[test]
fn gesture_yaml_dsl_and_themes() {
    // YAML declara el mismo modelo (playing + armado, como la demo).
    let yaml = "schema: 1\ntitle: T\ntheme: classic_synth\nrows:\n  - - id: transport\n      kind: transport_bar\n      label: TRANSPORT\n      transport: {bpm: 124, state: playing, position_beats: 18.5, record_armed: true, quantize: \"1/16\", metronome: true}\n";
    let (panel, theme) = crate::yaml::load_panel(yaml, None).unwrap();
    match &panel.rows[0][0].editor {
        Some(EditorDoc::Transport(doc)) => {
            assert_eq!(doc.state(), TransportState::Playing);
            assert!(doc.record_armed && doc.blink_on && doc.metronome);
            assert_eq!(doc.position_text(), "005.3.3");
            assert_eq!(doc.bpm(), 124.0);
        }
        _ => unreachable!(),
    }
    // Dibuja en todos los temas con los textos clave visibles.
    for theme in [
        Theme::classic_hardware(),
        Theme::modern_flat(),
        Theme::classic_synth(),
        Theme::west_coast(),
    ] {
        let dl = crate::draw_panel::draw_panel(&panel, &theme);
        let texts: Vec<String> = format!("{:?}", dl.shapes)
            .split('"')
            .map(str::to_string)
            .collect();
        for want in ["005.3.3", "124", "PLAY", "ARMED", "1/16", "CLICK", "TAP"] {
            assert!(
                texts.iter().any(|t| t == want),
                "{} en {}",
                want,
                theme.name
            );
        }
    }
    let _ = theme;

    // Gesto completo sobre el controlador: play, record (punch-in),
    // segmentado, metrónomo, nudge, tap, arrastre BPM y rueda.
    let mut p = Panel::new("T");
    p.rows.push(vec![Component::new(
        "transport",
        ComponentKind::TransportBar,
    )]);
    let mut c = PanelController::new(p, Theme::classic_synth());
    let cell = c.panel.layout()[0];
    let zone = |control: TransportControl| {
        transport_zones(cell)
            .into_iter()
            .find(|(k, _)| *k == control)
            .unwrap()
            .1
            .center()
    };
    let click = |c: &mut PanelController, control: TransportControl, now_ms: u64| {
        let p = zone(control);
        let _ = c.pointer_down(p.x, p.y, now_ms);
        let _ = c.pointer_up();
    };
    click(&mut c, TransportControl::Record, 0); // arma
    click(&mut c, TransportControl::Play, 100); // graba
    click(&mut c, TransportControl::Quantize(1), 200);
    click(&mut c, TransportControl::Metronome, 300);
    click(&mut c, TransportControl::BpmUp, 400);
    click(&mut c, TransportControl::Tap, 1000);
    click(&mut c, TransportControl::Tap, 1500); // 0,5 s -> 120 BPM
    let bpm_zone = zone(TransportControl::Bpm);
    let _ = c.pointer_down(bpm_zone.x, bpm_zone.y, 2000);
    let _ = c.pointer_move(bpm_zone.x, bpm_zone.y - 40.0, false); // +20
    let _ = c.pointer_up();
    let _ = c.wheel(bpm_zone.x, bpm_zone.y, 1.0, false); // +1
    assert!(c.tick_transport(0.5));
    match &c.panel.rows[0][0].editor {
        Some(EditorDoc::Transport(doc)) => {
            assert_eq!(doc.state(), TransportState::Recording);
            assert_eq!(doc.quantize, Quantize::Eighth);
            assert!(doc.metronome);
            assert_eq!(doc.bpm(), 141.0);
            assert!(doc.transport.position_beats() > 0.0);
        }
        _ => unreachable!(),
    }
    // DSL Rust (builder y macro) compila al mismo componente.
    let panel = crate::dsl::PanelBuilder::new("T")
        .theme("classic_synth")
        .row(|r| {
            r.transport_bar("transport", TransportBarDoc::new(98.0));
        })
        .build()
        .unwrap();
    assert!(matches!(
        panel.rows[0][0].editor,
        Some(EditorDoc::Transport(_))
    ));
    let panel = crate::panel! {
        title: "T",
        theme: "classic_synth",
        row {
            transport_bar transport label "TRANSPORT";
        }
    }
    .unwrap();
    assert_eq!(panel.rows[0][0].kind, ComponentKind::TransportBar);
}
