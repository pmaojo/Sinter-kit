//! Tests de las piezas micro: dial de programa, retroiluminado, mini LCD.

use crate::color::Color;
use crate::component::{Component, ComponentKind};
use crate::display::Rect;
use crate::draw_micro::{draw_backlit_button, draw_program_dial};
use crate::draw_micro_lcd::draw_mini_lcd;
use crate::interactive::PanelController;
use crate::panel::Panel;
use crate::theme::Theme;

fn micro_panel() -> Panel {
    crate::dsl::PanelBuilder::new("MICRO")
        .theme("micro_graphite")
        .section_row("PROGRAM", |r| {
            r.program_dial("prog", "HOUSE|TECHNO|AMBIENT|GAME")
                .label("PROGRAM SELECT")
                .value(0.0);
            r.backlit_button("vocoder", Color::rgb(92, 220, 120))
                .label("VOCODER");
            r.mini_lcd("lcd", "A.11 SYNTH").label("EDIT");
        })
        .build()
        .unwrap()
}

#[test]
fn micro_pieces_declare_in_dsl_and_yaml() {
    let panel = micro_panel();
    assert_eq!(panel.theme_name, "micro_graphite");
    assert!(matches!(
        panel.rows[0][0].kind,
        ComponentKind::ProgramDial(4)
    ));
    let yaml = "schema: 1\ntitle: MICRO\ntheme: micro_graphite\nrows:\n  - - {id: prog, kind: program_dial, positions: 8, text: \"A|B|C|D|E|F|G|H\", value: 0.43}\n    - {id: arp, kind: backlit_button, color: \"#b2a4e8\", value: 1.0}\n    - {id: lcd, kind: mini_lcd, text: \"B.02 BASS\", value: 0.2, value_r: 0.5, aux: 0.6}\n";
    let (panel, theme) = crate::yaml::load_panel(yaml, None).unwrap();
    assert_eq!(theme.name, "micro_graphite");
    assert!(matches!(
        panel.rows[0][0].kind,
        ComponentKind::ProgramDial(8)
    ));
    assert!(matches!(
        panel.rows[0][1].kind,
        ComponentKind::BacklitButton(_)
    ));
    assert!(matches!(panel.rows[0][2].kind, ComponentKind::MiniLcd));
    assert!(crate::draw_panel::draw_panel(&panel, &theme).shapes.len() >= 4);
}

#[test]
fn micro_gesture_dial_steps_and_backlit_toggles() {
    let mut c = PanelController::new(micro_panel(), Theme::micro_graphite());
    let rects = c.panel.layout();
    let (dial, btn) = (rects[0], rects[1]);
    // Clic en el dial: avanza una categoría (4 posiciones, paso 1/3).
    let ev = c.pointer_down(dial.x + 20.0, dial.y + 20.0, 0);
    assert!((ev[0].value - 1.0 / 3.0).abs() < 1e-6, "{ev:?}");
    // Rueda y flecha: pasos enteros de categoría, sin valores intermedios.
    let ev = c.wheel(dial.x + 20.0, dial.y + 20.0, 1.0, false);
    assert!((ev[0].value - 2.0 / 3.0).abs() < 1e-6);
    let ev = c.key("ArrowLeft", false);
    assert!((ev[0].value - 1.0 / 3.0).abs() < 1e-6);
    // Retroiluminado: clic y Espacio basculan; la rueda no lo toca.
    let ev = c.pointer_down(btn.x + 10.0, btn.y + 10.0, 0);
    assert_eq!(ev[0].value, 1.0);
    assert!(c.wheel(btn.x + 10.0, btn.y + 10.0, 1.0, false).is_empty());
    let ev = c.key(" ", false);
    assert_eq!(ev[0].value, 0.0);
}

#[test]
fn micro_draws_glow_and_graph() {
    let theme = Theme::micro_graphite();
    let cell = Rect::new(0.0, 0.0, 360.0, 216.0);
    let mut dial = Component::new("prog", ComponentKind::ProgramDial(8));
    dial.value = 3.0 / 7.0;
    assert!(draw_program_dial(&theme, cell, &dial, 8).len() > 20);
    let mut btn = Component::new("v", ComponentKind::BacklitButton(Color::rgb(92, 220, 120)));
    let off = draw_backlit_button(
        &theme,
        Rect::new(0.0, 0.0, 72.0, 84.0),
        &btn,
        Color::rgb(92, 220, 120),
    );
    btn.value = 1.0;
    let on = draw_backlit_button(
        &theme,
        Rect::new(0.0, 0.0, 72.0, 84.0),
        &btn,
        Color::rgb(92, 220, 120),
    );
    assert!(on.len() > off.len(), "encendido añade halo");
    let mut lcd = Component::new("lcd", ComponentKind::MiniLcd);
    lcd.text = "A.11 SYNTH".into();
    lcd.aux = 0.6;
    assert!(draw_mini_lcd(&theme, Rect::new(0.0, 0.0, 252.0, 168.0), &lcd).len() > 15);
}
