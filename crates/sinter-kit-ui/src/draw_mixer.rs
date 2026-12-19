//! Dibujo del mixer strip: compone mini knobs, botones con LED, fader
//! largo y medidor LED sobre una placa de canal con nombre.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_mixer_fader::fader_and_meter;
use crate::draw_util::{contact_shadow, cylinder};
use crate::editors::EditorDoc;
use crate::mixer::{ChannelStrip, StripControl};
use crate::theme::Theme;

/// Zonas tocables del strip (dibujo y gesto comparten geometría).
#[must_use]
pub fn strip_zones(cell: Rect) -> Vec<(StripControl, Rect)> {
    let knob = |cx: f32, cy: f32, r: f32| Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
    let cx = cell.center().x;
    vec![
        (StripControl::Gain, knob(cx, cell.y + 62.0, 27.0)),
        (
            StripControl::EqHigh,
            knob(cell.x + 42.0, cell.y + 128.0, 21.0),
        ),
        (StripControl::EqMid, knob(cx, cell.y + 128.0, 21.0)),
        (
            StripControl::EqLow,
            knob(cell.x + cell.w - 42.0, cell.y + 128.0, 21.0),
        ),
        (
            StripControl::SendA,
            knob(cell.x + 62.0, cell.y + 186.0, 21.0),
        ),
        (
            StripControl::SendB,
            knob(cell.x + cell.w - 62.0, cell.y + 186.0, 21.0),
        ),
        (StripControl::Pan, knob(cx, cell.y + 240.0, 24.0)),
        (
            StripControl::Mute,
            Rect::new(cell.x + 20.0, cell.y + 272.0, 72.0, 28.0),
        ),
        (
            StripControl::Solo,
            Rect::new(cell.x + cell.w - 92.0, cell.y + 272.0, 72.0, 28.0),
        ),
        (
            StripControl::Fader,
            Rect::new(cell.x + 30.0, cell.y + 318.0, 70.0, 232.0),
        ),
    ]
}

fn mini_knob(theme: &Theme, zone: Rect, value: f32, cap: Color, out: &mut Vec<Shape>) {
    let c = zone.center();
    let r = zone.w / 2.0 - 5.0;
    // Ticks cortos y finos: escala, no sol.
    for i in 0..=10 {
        let angle = -135.0 + i as f32 * 27.0;
        out.push(Shape::Line {
            from: Point::polar(c, r + 3.0, angle),
            to: Point::polar(c, r + if i % 5 == 0 { 7.0 } else { 5.0 }, angle),
            stroke: Stroke::new(theme.tick.with_alpha(150), 1.0),
        });
    }
    out.push(contact_shadow(theme, c, r, r * 0.92));
    out.extend(cylinder(theme, c, r, Color::rgb(34, 33, 36)));
    let (lx, ly) = theme.light.direction();
    out.push(Shape::Circle {
        center: c,
        radius: r * 0.62,
        fill: Some(Paint::lit(
            c,
            r * 0.62,
            (lx, ly),
            cap.lighten(0.16),
            cap.darken(0.34),
        )),
        stroke: Some(Stroke::new(cap.darken(0.55), 1.0)),
    });
    let angle = -135.0 + value.clamp(0.0, 1.0) * 270.0;
    out.push(Shape::Line {
        from: Point::polar(c, r * 0.30, angle),
        to: Point::polar(c, r * 0.92, angle),
        stroke: Stroke::new(Color::rgb(245, 242, 235), 2.2),
    });
}

fn caption(theme: &Theme, x: f32, y: f32, text: &str) -> Shape {
    Shape::Text {
        pos: Point::new(x, y),
        content: text.into(),
        size: 9.5,
        color: theme.label_dim,
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: 1.2,
    }
}

fn led_button(theme: &Theme, rect: Rect, text: &str, on: bool, color: Color, out: &mut Vec<Shape>) {
    let (lx, ly) = theme.light.direction();
    let base = if on { color } else { Color::rgb(44, 43, 46) };
    out.push(Shape::Rect {
        rect: Rect::new(rect.x, rect.y + 2.0, rect.w, rect.h),
        radius: 5.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 120))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect,
        radius: 5.0,
        fill: Some(Paint::lit(
            rect.center(),
            rect.w / 2.0,
            (lx, ly),
            base.lighten(0.18),
            base.darken(0.32),
        )),
        stroke: Some(Stroke::new(base.darken(0.55), 1.0)),
    });
    if on {
        out.push(Shape::Rect {
            rect: rect.inset(-2.5),
            radius: 7.0,
            fill: Some(Paint::solid(color.with_alpha(34))),
            stroke: None,
        });
    }
    out.push(Shape::Text {
        pos: Point::new(rect.center().x, rect.center().y + 4.5),
        content: text.into(),
        size: 12.0,
        color: if on {
            Color::rgb(20, 18, 16)
        } else {
            theme.label_dim
        },
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: 1.0,
    });
}

/// Dibuja un canal completo.
#[must_use]
pub fn draw_mixer_strip(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = ChannelStrip::default();
    let ch = match &comp.editor {
        Some(EditorDoc::Mixer(ch)) => ch,
        _ => &fallback,
    };
    let mut out = vec![
        Shape::Rect {
            rect: cell,
            radius: 10.0,
            fill: Some(Paint::Linear {
                from: Point::new(cell.x, cell.y),
                to: Point::new(cell.x, cell.y + cell.h),
                stops: vec![
                    crate::display::Stop::new(0.0, theme.panel_top.lighten(0.05)),
                    crate::display::Stop::new(1.0, theme.panel_bottom.darken(0.12)),
                ],
            }),
            stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
        },
        // Franja de color del canal arriba.
        Shape::Rect {
            rect: Rect::new(cell.x + 10.0, cell.y + 8.0, cell.w - 20.0, 5.0),
            radius: 2.5,
            fill: Some(Paint::solid(ch.color)),
            stroke: None,
        },
    ];
    let zones = strip_zones(cell);
    let zone = |c: StripControl| zones.iter().find(|(k, _)| *k == c).unwrap().1;
    let gray = Color::rgb(150, 152, 156);
    mini_knob(theme, zone(StripControl::Gain), ch.gain, ch.color, &mut out);
    out.push(caption(theme, cell.center().x, cell.y + 98.0, "GAIN"));
    for (control, text) in [
        (StripControl::EqHigh, "HI"),
        (StripControl::EqMid, "MID"),
        (StripControl::EqLow, "LOW"),
    ] {
        let z = zone(control);
        mini_knob(theme, z, ch.get(control), gray, &mut out);
        out.push(caption(theme, z.center().x, cell.y + 160.0, text));
    }
    for (control, text) in [
        (StripControl::SendA, "AUX A"),
        (StripControl::SendB, "AUX B"),
    ] {
        let z = zone(control);
        mini_knob(
            theme,
            z,
            ch.get(control),
            Color::rgb(62, 143, 138),
            &mut out,
        );
        out.push(caption(theme, z.center().x, cell.y + 218.0, text));
    }
    mini_knob(theme, zone(StripControl::Pan), ch.pan, gray, &mut out);
    out.push(caption(theme, cell.center().x, cell.y + 272.0 - 6.0, "PAN"));
    led_button(
        theme,
        zone(StripControl::Mute),
        "MUTE",
        ch.mute,
        Color::rgb(232, 72, 52),
        &mut out,
    );
    led_button(
        theme,
        zone(StripControl::Solo),
        "SOLO",
        ch.solo,
        Color::rgb(238, 190, 60),
        &mut out,
    );
    fader_and_meter(theme, cell, ch, &mut out);
    // Placa de nombre abajo, como cinta de consola.
    let plate = Rect::new(cell.x + 12.0, cell.y + cell.h - 38.0, cell.w - 24.0, 26.0);
    out.push(Shape::Rect {
        rect: plate,
        radius: 3.0,
        fill: Some(Paint::solid(Color::rgb(232, 226, 210))),
        stroke: Some(Stroke::new(Color::rgba(0, 0, 0, 90), 0.8)),
    });
    out.push(Shape::Text {
        pos: Point::new(plate.center().x, plate.center().y + 5.0),
        content: comp.label.clone(),
        size: 13.0,
        color: Color::rgb(34, 32, 30),
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: 1.5,
    });
    out
}
