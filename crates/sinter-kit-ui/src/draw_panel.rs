//! Panel completo a display list: fondo, título, tornillos y componentes.

use crate::color::Color;
use crate::component::ComponentKind;
use crate::display::{Anchor, DisplayList, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_banana::draw_banana_jack;
use crate::draw_buttons::{
    draw_latching_button, draw_led_button, draw_membrane_button, draw_preset_button,
};
use crate::draw_curves::{draw_envelope, draw_eq};
use crate::draw_displays::{draw_lcd, draw_led_display, draw_led_meter, draw_step_row};
use crate::draw_fader::{draw_button, draw_fader};
use crate::draw_keys::{draw_piano, draw_wheel};
use crate::draw_knob::draw_knob;
use crate::draw_micro::{draw_backlit_button, draw_program_dial};
use crate::draw_micro_lcd::draw_mini_lcd;
use crate::draw_mixer::draw_mixer_strip;
use crate::draw_pads::{draw_hslider, draw_pad, draw_xy_pad};
use crate::draw_patchbay::draw_patchbay;
use crate::draw_piano_roll::draw_piano_roll;
use crate::draw_rocker::draw_rocker;
use crate::draw_switches::{draw_bat_toggle, draw_jack, draw_led, draw_rotary_switch};
use crate::draw_timeline::draw_timeline;
use crate::draw_transport::draw_transport_bar;
use crate::draw_util::screw;
use crate::draw_vu::draw_vu_twin;
use crate::draw_waveform::draw_waveform;
use crate::panel::{Panel, CHEEK_W, GAP, MARGIN, SECTION_H, TITLE_H};
use crate::theme::Theme;

/// Lateral de madera con veta procedural y sombra interior.
fn cheek(theme: &Theme, x: f32, h: f32, flip: bool) -> Vec<Shape> {
    let mut shapes = vec![Shape::Rect {
        rect: Rect::new(x, 0.0, CHEEK_W, h),
        radius: 14.0,
        fill: Some(Paint::Linear {
            from: Point::new(x, 0.0),
            to: Point::new(x + CHEEK_W, 0.0),
            stops: if flip {
                vec![
                    Stop::new(0.0, theme.cheek_dark),
                    Stop::new(0.75, theme.cheek),
                    Stop::new(1.0, theme.cheek.lighten(0.14)),
                ]
            } else {
                vec![
                    Stop::new(0.0, theme.cheek.lighten(0.14)),
                    Stop::new(0.25, theme.cheek),
                    Stop::new(1.0, theme.cheek_dark),
                ]
            },
        }),
        stroke: None,
    }];
    // Veta sutil: líneas onduladas deterministas, sin bitmap ni rayas.
    for i in 0..11 {
        let gx = x + 2.5 + i as f32 * 3.1;
        let wob = ((i * 37) % 5) as f32 - 2.0;
        shapes.push(Shape::Path {
            cmds: vec![
                crate::display::PathCmd::Move(Point::new(gx, 6.0)),
                crate::display::PathCmd::Quad(
                    Point::new(gx + wob, h * 0.35),
                    Point::new(gx - wob * 0.6, h * 0.62),
                ),
                crate::display::PathCmd::Quad(
                    Point::new(gx + wob * 0.8, h * 0.85),
                    Point::new(gx, h - 6.0),
                ),
            ],
            fill: None,
            stroke: Some(Stroke::new(
                if i % 3 == 0 {
                    theme.cheek.lighten(0.22).with_alpha(38)
                } else {
                    theme
                        .cheek_dark
                        .with_alpha(if i % 2 == 0 { 58 } else { 36 })
                },
                if i % 4 == 0 { 1.5 } else { 0.8 },
            )),
        });
    }
    // Nudos tenues y canto: luz en el borde interior, sombra fuera.
    for (fy, r) in [(0.28, 4.5), (0.72, 3.4)] {
        for k in 1..=3 {
            shapes.push(Shape::Ellipse {
                center: Point::new(x + CHEEK_W / 2.0, h * fy),
                rx: r * k as f32 * 0.55,
                ry: r * k as f32,
                fill: None,
                stroke: Some(Stroke::new(theme.cheek_dark.with_alpha(34), 0.9)),
            });
        }
    }
    let inner = if flip { x + 1.2 } else { x + CHEEK_W - 1.2 };
    let outer = if flip { x + CHEEK_W - 1.2 } else { x + 1.2 };
    for (ex, c) in [
        (inner, Color::rgba(255, 230, 200, 64)),
        (outer, Color::rgba(0, 0, 0, 110)),
    ] {
        shapes.push(Shape::Line {
            from: Point::new(ex, 14.0),
            to: Point::new(ex, h - 14.0),
            stroke: Stroke::new(c, 1.6),
        });
    }
    shapes
}

/// Dibuja el panel entero con el tema dado.
#[must_use]
#[rustfmt::skip]
pub fn draw_panel(panel: &Panel, theme: &Theme) -> DisplayList {
    let (w, h) = panel.size();
    let cheek_w = if panel.wood_cheeks { CHEEK_W } else { 0.0 };
    let mut dl = DisplayList::new(w, h);
    if panel.wood_cheeks {
        dl.extend(cheek(theme, 0.0, h, false));
        dl.extend(cheek(theme, w - CHEEK_W, h, true));
    }
    dl.push(Shape::Rect {
        rect: Rect::new(cheek_w, 0.0, w - cheek_w * 2.0, h),
        radius: theme.corner_radius,
        fill: Some(Paint::Linear {
            from: Point::new(0.0, 0.0),
            to: Point::new(0.0, h),
            stops: vec![
                Stop::new(0.0, theme.panel_top),
                Stop::new(1.0, theme.panel_bottom),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 2.0)),
    });
    if theme.brushed_panel {
        // Cepillado horizontal del aluminio: líneas finas alternas.
        let mut yy = 3.0;
        let mut i = 0;
        while yy < h - 3.0 {
            dl.push(Shape::Line {
                from: Point::new(cheek_w + 4.0, yy),
                to: Point::new(w - cheek_w - 4.0, yy),
                stroke: Stroke::new(
                    if i % 2 == 0 {
                        Color::rgba(255, 255, 255, 16)
                    } else {
                        Color::rgba(70, 76, 84, 13)
                    },
                    1.0,
                ),
            });
            yy += 3.0;
            i += 1;
        }
    }
    // Luz rasante superior del panel.
    dl.push(Shape::Line {
        from: Point::new(cheek_w + 16.0, 2.5),
        to: Point::new(w - cheek_w - 16.0, 2.5),
        stroke: Stroke::new(Color::rgba(255, 255, 255, (80.0 * theme.relief) as u8), 1.6),
    });
    dl.push(Shape::Text {
        pos: Point::new(w / 2.0, 32.0),
        content: panel.title.clone(),
        size: theme.label_size + 6.5,
        color: theme.label,
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: 4.0,
    });
    for (sx, sy) in [
        (cheek_w + 18.0, 18.0),
        (w - cheek_w - 18.0, 18.0),
        (cheek_w + 18.0, h - 18.0),
        (w - cheek_w - 18.0, h - 18.0),
    ] {
        dl.push(Shape::Circle {
            center: Point::new(sx, sy + 0.8),
            radius: 7.6,
            stroke: None,
            fill: Some(Paint::solid(Color::rgba(0, 0, 0, 110))),
        });
        dl.push(Shape::Circle {
            center: Point::new(sx, sy),
            radius: 7.4,
            fill: None,
            stroke: Some(Stroke::new(Color::rgba(255, 255, 255, 42), 1.0)),
        });
        dl.extend(screw(theme, Point::new(sx, sy), 6.0));
    }
    // Secciones: etiqueta en mayúsculas y línea divisoria fina.
    let mut y = TITLE_H;
    for (i, row) in panel.rows.iter().enumerate() {
        if let Some(name) = panel.section(i) {
            let x = cheek_w + MARGIN;
            if let Some(stripe) = theme.section_stripe {
                // Franja de sección naranja→rojo con el nombre en blanco.
                let band = Rect::new(x, y + 3.0, w - cheek_w * 2.0 - MARGIN * 2.0, 21.0);
                dl.push(Shape::Rect { rect: band, radius: 3.0,
                    fill: Some(Paint::Linear { from: Point::new(band.x, band.y),
                        to: Point::new(band.x + band.w, band.y),
                        stops: vec![Stop::new(0.0, stripe), Stop::new(0.55, stripe.mix(theme.danger, 0.45)),
                                    Stop::new(1.0, theme.danger.darken(0.18))] }),
                    stroke: Some(Stroke::new(theme.panel_edge, 0.8)) });
                dl.push(Shape::Line { from: Point::new(band.x + 4.0, band.y + 2.2),
                    to: Point::new(band.x + band.w - 4.0, band.y + 2.2),
                    stroke: Stroke::new(Color::rgba(255, 255, 255, 90), 1.2) });
                dl.push(Shape::Text { pos: Point::new(x + 10.0, y + 18.5),
                    content: name.to_uppercase(), size: theme.label_size + 1.5,
                    color: Color::rgb(255, 255, 255), anchor: Anchor::Start,
                    bold: true, letter_spacing: 3.0 });
                y += SECTION_H + row.iter().map(|c| c.cell_size().1).fold(0.0, f32::max) + GAP;
                continue;
            }
            dl.push(Shape::Text {
                pos: Point::new(x, y + 19.0),
                content: name.to_uppercase(),
                size: theme.label_size + 1.0,
                color: theme.label,
                anchor: Anchor::Start,
                bold: true,
                letter_spacing: if theme.label_size < 12.0 { 1.6 } else { 3.0 },
            });
            let text_w = name.len() as f32 * 12.5 + 18.0;
            for (dy, c) in [
                (16.2, Color::rgba(0, 0, 0, 90)),
                (15.0, theme.label_dim.with_alpha(130)),
            ] {
                dl.push(Shape::Line {
                    from: Point::new(x + text_w, y + dy),
                    to: Point::new(w - cheek_w - MARGIN, y + dy),
                    stroke: Stroke::new(c, 1.0),
                });
            }
            y += SECTION_H;
        }
        y += row.iter().map(|c| c.cell_size().1).fold(0.0, f32::max) + GAP;
    }
    // Fondo, título y tornillos: capa estática cacheable por los renderers.
    let background = std::mem::take(&mut dl.shapes);
    dl.push(Shape::Layer {
        id: "panel".into(),
        dynamic: false,
        shapes: background,
    });
    // Cada control es su propia capa dinámica: al girar un knob solo se
    // re-tesela/repinta ese control, no el panel entero.
    let rects = panel.layout();
    for (comp, cell) in panel.rows.iter().flatten().zip(rects.iter()) {
        let shapes = match comp.kind {
            ComponentKind::Knob(model) => draw_knob(theme, *cell, comp, model),
            ComponentKind::Fader(model) => draw_fader(theme, *cell, comp, model),
            ComponentKind::VuTwin => draw_vu_twin(theme, *cell, comp),
            ComponentKind::Button(color) => draw_button(theme, *cell, comp, color),
            ComponentKind::Rocker(model) => draw_rocker(theme, *cell, comp, model),
            ComponentKind::Led(color) => draw_led(theme, *cell, comp, color),
            ComponentKind::LedButton(color) => draw_led_button(theme, *cell, comp, color),
            ComponentKind::BatToggle => draw_bat_toggle(theme, *cell, comp),
            ComponentKind::MembraneButton(color) => draw_membrane_button(theme, *cell, comp, color),
            ComponentKind::LatchingButton(color) => draw_latching_button(theme, *cell, comp, color),
            ComponentKind::RotarySwitch(n) => draw_rotary_switch(theme, *cell, comp, n),
            ComponentKind::Jack => draw_jack(theme, *cell, comp),
            ComponentKind::BananaJack(color) => draw_banana_jack(theme, *cell, comp, color),
            ComponentKind::Lcd => draw_lcd(theme, *cell, comp),
            ComponentKind::LedDisplay => draw_led_display(theme, *cell, comp),
            ComponentKind::PresetButton(c) => draw_preset_button(theme, *cell, comp, c),
            ComponentKind::Pad(color) => draw_pad(theme, *cell, comp, color),
            ComponentKind::StepRow => draw_step_row(theme, *cell, comp),
            ComponentKind::XyPad => draw_xy_pad(theme, *cell, comp),
            ComponentKind::HSlider => draw_hslider(theme, *cell, comp),
            ComponentKind::LedMeter => draw_led_meter(theme, *cell, comp),
            ComponentKind::Piano => draw_piano(theme, *cell, comp),
            ComponentKind::PitchBend => draw_wheel(theme, *cell, comp, true),
            ComponentKind::ModWheel => draw_wheel(theme, *cell, comp, false),
            ComponentKind::PianoRoll => draw_piano_roll(theme, *cell, comp),
            ComponentKind::Timeline => draw_timeline(theme, *cell, comp),
            ComponentKind::Waveform => draw_waveform(theme, *cell, comp),
            ComponentKind::MixerStrip => draw_mixer_strip(theme, *cell, comp),
            ComponentKind::Envelope => draw_envelope(theme, *cell, comp),
            ComponentKind::EqCurve => draw_eq(theme, *cell, comp),
            ComponentKind::TransportBar => draw_transport_bar(theme, *cell, comp),
            ComponentKind::PatchBay => draw_patchbay(theme, *cell, comp),
            ComponentKind::ProgramDial(n) => draw_program_dial(theme, *cell, comp, n),
            ComponentKind::BacklitButton(c) => draw_backlit_button(theme, *cell, comp, c),
            ComponentKind::MiniLcd => draw_mini_lcd(theme, *cell, comp),
        };
        dl.push(Shape::Layer {
            id: comp.id.clone(),
            dynamic: true,
            shapes,
        });
    }
    dl
}
