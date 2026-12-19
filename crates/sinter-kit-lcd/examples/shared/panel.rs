//! Panel representativo compartido por bench y simulador: knobs
//! (moleteado/estriado), VU doble, faders, pad, botón retroiluminado
//! y LED con glow, vía la display list real del kit.

use sinter_kit_ui::color::Color;
use sinter_kit_ui::component::{Component, ComponentKind, FaderModel, KnobModel};
use sinter_kit_ui::display::DisplayList;
use sinter_kit_ui::panel::Panel;
use sinter_kit_ui::theme::Theme;

pub fn bench_panel() -> DisplayList {
    let mut p = Panel::new("ACID");
    let knob = |id: &str, m: KnobModel, v: f32| {
        let mut c = Component::new(id, ComponentKind::Knob(m));
        c.value = v;
        c
    };
    let mut vu = Component::new("vu", ComponentKind::VuTwin);
    vu.value = 0.72;
    vu.value_r = 0.58;
    let mut led = Component::new("led", ComponentKind::Led(Color::rgb(255, 60, 40)));
    led.value = 1.0;
    p.rows.push(vec![
        knob("cutoff", KnobModel::KnurledAlu, 0.7),
        knob("reso", KnobModel::FineRibbed, 0.35),
        vu,
        led,
    ]);
    let fader = |id: &str, v: f32| {
        let mut c = Component::new(id, ComponentKind::Fader(FaderModel::MixerConcave));
        c.value = v;
        c
    };
    let mut pad = Component::new("pad", ComponentKind::Pad(Color::rgb(255, 140, 40)));
    pad.value = 0.9;
    let mut btn = Component::new(
        "btn",
        ComponentKind::BacklitButton(Color::rgb(60, 200, 120)),
    );
    btn.value = 1.0;
    p.rows
        .push(vec![fader("ch1", 0.8), fader("ch2", 0.45), pad, btn]);
    sinter_kit_ui::draw_panel(&p, &Theme::classic_hardware())
}
