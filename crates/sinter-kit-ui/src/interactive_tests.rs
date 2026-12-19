use super::*;
use crate::component::{Component, KnobModel, RockerModel};
fn controller() -> PanelController {
    let mut p = Panel::new("T");
    let mut k = Component::new("k", ComponentKind::Knob(KnobModel::ChickenHead));
    k.value = 0.5;
    k.default = 0.25;
    p.rows.push(vec![k]);
    PanelController::new(p, Theme::classic_hardware())
}
#[test]
fn drag_wheel_key_and_double_click() {
    let mut c = controller();
    let rect = c.panel.layout()[0];
    let (cx, cy) = (rect.x + 10.0, rect.y + 10.0);
    assert_eq!(c.pointer_down(cx, cy, 0)[0].phase, GesturePhase::Begin);
    let ev = c.pointer_move(cx, cy - 85.0, false);
    assert!((ev[0].value - 1.0).abs() < 1e-6);
    assert_eq!(c.pointer_up()[0].phase, GesturePhase::End);
    // Doble clic rápido: reset al default.
    let _ = c.pointer_down(cx, cy, 1_000);
    let _ = c.pointer_up();
    let ev = c.pointer_down(cx, cy, 1_100);
    assert!((ev[0].value - 0.25).abs() < 1e-6);
    assert!(!c.wheel(cx, cy, 1.0, false).is_empty());
    assert!(!c.key("ArrowDown", false).is_empty());
    assert!(c.is_dirty());
    c.mark_clean();
    assert!(!c.is_dirty());
}
#[test]
fn rocker_toggles_by_click_and_space() {
    let mut p = Panel::new("T");
    let mut r = Component::new("mod", ComponentKind::Rocker(RockerModel::Orange));
    r.value = 0.0;
    p.rows.push(vec![r]);
    let mut c = PanelController::new(p, Theme::classic_synth());
    let rect = c.panel.layout()[0];
    let ev = c.pointer_down(rect.x + 5.0, rect.y + 5.0, 0);
    assert_eq!(ev[0].value, 1.0);
    let ev = c.key(" ", false);
    assert_eq!(ev[0].value, 0.0);
    assert!(c.wheel(rect.x + 5.0, rect.y + 5.0, 1.0, false).is_empty());
}
#[test]
fn vu_tick_moves_needle_and_marks_dirty() {
    let mut p = Panel::new("T");
    p.rows
        .push(vec![Component::new("vu", ComponentKind::VuTwin)]);
    let mut c = PanelController::new(p, Theme::classic_hardware());
    c.mark_clean();
    let mut moved = false;
    for _ in 0..120 {
        moved |= c.tick_vu(1.0 / 60.0, 0.12, 0.12);
    }
    assert!(moved && c.is_dirty());
    assert!(c.panel.rows[0][0].value > 0.5);
}
#[test]
fn new_elements_gesture() {
    use crate::color::Color;
    let mut p = Panel::new("T");
    p.rows.push(vec![
        Component::new("sw", ComponentKind::BatToggle),
        Component::new("rot", ComponentKind::RotarySwitch(5)),
        Component::new("pad", ComponentKind::Pad(Color::rgb(238, 106, 32))),
        Component::new("pitch", ComponentKind::PitchBend),
    ]);
    p.rows.push(vec![
        Component::new("steps", ComponentKind::StepRow),
        Component::new("xy", ComponentKind::XyPad),
        Component::new("keys", ComponentKind::Piano),
    ]);
    let mut c = PanelController::new(p, Theme::classic_synth());
    let rects = c.panel.layout();
    let hit = |c: &mut PanelController, i: usize| {
        let r = rects[i];
        c.pointer_down(r.x + r.w / 2.0, r.y + r.h / 2.0, 0)
    };
    assert_eq!(hit(&mut c, 0)[0].value, 1.0); // palanca on
    assert_eq!(hit(&mut c, 1)[0].value, 0.75); // rotativo 0.5 -> siguiente
    let ev = hit(&mut c, 2);
    assert!(ev[0].value > 0.4); // pad golpeado
    assert_eq!(c.pointer_up()[0].value, 0.0); // pad suelta
    let _ = hit(&mut c, 3);
    let r = rects[3];
    let _ = c.pointer_move(r.x, r.y - 80.0, false);
    assert_eq!(c.pointer_up()[0].value, 0.5); // pitch vuelve a centro
    let before = c.panel.rows[1][0].steps;
    let r = rects[4];
    let _ = c.pointer_down(r.x + 30.0, r.y + r.h / 2.0, 0);
    assert_ne!(c.panel.rows[1][0].steps, before); // paso basculado
    let _ = hit(&mut c, 5);
    assert!((c.panel.rows[1][1].value - 0.5).abs() < 0.1);
    assert!((c.panel.rows[1][1].value_r - 0.5).abs() < 0.1);
    let _ = c.pointer_up();
    let ev = hit(&mut c, 6);
    assert!(ev[0].value > 0.0 && ev[0].value <= 1.0); // nota de piano
    let _ = c.pointer_up();
    assert_eq!(c.panel.rows[1][2].aux, 0.0);
}
#[test]
fn classic_buttons_momentary_latching_and_yaml() {
    use crate::color::Color;
    let (panel, _) = crate::yaml::load_panel(
        "schema: 1\ntitle: B\ntheme: classic_synth\nrows:\n  - - id: mem\n      \
         kind: membrane_button\n      label: MEMBRANE\n    - id: latch\n      \
         kind: latching_button\n      label: LATCH\n",
        None,
    )
    .unwrap();
    assert!(matches!(
        panel.rows[0][0].kind,
        ComponentKind::MembraneButton(_)
    ));
    assert!(matches!(
        panel.rows[0][1].kind,
        ComponentKind::LatchingButton(_)
    ));
    let _ = Color::rgb(0, 0, 0);
    let mut c = PanelController::new(panel, Theme::classic_synth());
    let rects = c.panel.layout();
    let hit = |c: &mut PanelController, i: usize| {
        let r = rects[i];
        c.pointer_down(r.x + r.w / 2.0, r.y + r.h / 2.0, 0)
    };
    // Membrana momentánea: 1 al contacto, 0 al soltar.
    let ev = hit(&mut c, 0);
    assert_eq!((ev[0].value, ev[0].phase), (1.0, GesturePhase::Begin));
    let ev = c.pointer_up();
    assert_eq!((ev[0].value, ev[0].phase), (0.0, GesturePhase::End));
    // Enclavamiento: queda hundido tras soltar; segundo clic libera.
    assert_eq!(hit(&mut c, 1)[0].value, 1.0);
    assert!(c.pointer_up().is_empty());
    assert_eq!(c.panel.rows[0][1].value, 1.0);
    assert_eq!(c.key(" ", false)[0].value, 0.0);
    let r = rects[1];
    assert!(c.wheel(r.x + 5.0, r.y + 5.0, 1.0, false).is_empty());
}
