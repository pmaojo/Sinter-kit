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
