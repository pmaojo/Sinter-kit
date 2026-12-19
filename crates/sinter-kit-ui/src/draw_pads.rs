//! Pad de batería, XY pad, slider horizontal, piano y ruedas pitch/mod.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

pub use crate::draw_xy::{draw_hslider, draw_xy_pad, xy_rect};

/// LED pequeño con bisel y glow contenido (no halo difuso).
pub(crate) fn small_led(theme: &Theme, c: Point, r: f32, color: Color, level: f32) -> Vec<Shape> {
    let (lx, ly) = theme.light.direction();
    let mut v = Vec::new();
    if level > 0.02 {
        v.push(Shape::Circle {
            center: c,
            radius: r * 2.1,
            stroke: None,
            fill: Some(Paint::Radial {
                center: c,
                radius: r * 2.1,
                stops: vec![
                    Stop::new(0.0, color.with_alpha((90.0 * level) as u8)),
                    Stop::new(1.0, color.with_alpha(0)),
                ],
            }),
        });
    }
    v.push(Shape::Circle {
        center: c,
        radius: r + 1.6,
        stroke: Some(Stroke::new(Color::rgb(8, 8, 8), 0.9)),
        fill: Some(Paint::lit(
            c,
            r + 1.6,
            (lx, ly),
            Color::rgb(86, 84, 80),
            Color::rgb(26, 25, 24),
        )),
    });
    let lens = color.darken(0.72).mix(color.lighten(0.18), level);
    v.push(Shape::Circle {
        center: c,
        radius: r,
        stroke: Some(Stroke::new(color.darken(0.7), 0.8)),
        fill: Some(Paint::Radial {
            center: Point::new(c.x + lx * r * 0.35, c.y + ly * r * 0.35),
            radius: r * 1.5,
            stops: vec![
                Stop::new(0.0, lens.lighten(0.35 * level + 0.08)),
                Stop::new(1.0, lens.darken(0.3)),
            ],
        }),
    });
    v.push(Shape::Circle {
        center: Point::new(c.x + lx * r * 0.42, c.y + ly * r * 0.42),
        radius: r * 0.26,
        stroke: None,
        fill: Some(Paint::solid(Color::rgba(
            255,
            255,
            255,
            (60.0 + 130.0 * level) as u8,
        ))),
    });
    v
}

#[must_use]
pub fn draw_pad(theme: &Theme, cell: Rect, comp: &Component, color: Color) -> Vec<Shape> {
    let hit = comp.value.clamp(0.0, 1.0);
    let pad = Rect::new(cell.x + 10.0, cell.y + 12.0, cell.w - 20.0, 74.0);
    let mut out = vec![contact_shadow(theme, pad.center(), pad.w / 2.0, 40.0)];
    // Marco y goma del pad; al golpearse se hunde y se ilumina el color.
    out.push(Shape::Rect {
        rect: pad.inset(-5.0),
        radius: 12.0,
        fill: Some(Paint::solid(Color::rgb(10, 10, 10))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
    let dy = hit * 3.0;
    let rubber = Color::rgb(42, 41, 40).mix(color.darken(0.38), hit * 0.42);
    out.push(Shape::Rect {
        rect: Rect::new(pad.x, pad.y + dy, pad.w, pad.h - dy),
        radius: 10.0,
        fill: Some(Paint::lit(
            pad.center(),
            pad.w / 2.0,
            theme.light.direction(),
            rubber.lighten(0.20 - hit * 0.06),
            rubber.darken(0.5),
        )),
        stroke: Some(Stroke::new(rubber.darken(0.7), 1.2)),
    });
    if hit > 0.02 {
        out.push(Shape::Rect {
            rect: pad.inset(-3.5),
            radius: 13.0,
            fill: Some(Paint::solid(color.with_alpha((30.0 * hit) as u8))),
            stroke: None,
        });
    }
    // Plato hundido del dedo + textura de goma (puntos tenues).
    let dish = Rect::new(
        pad.x + 7.0,
        pad.y + dy + 7.0,
        pad.w - 14.0,
        pad.h - dy - 14.0,
    );
    out.push(Shape::Rect {
        rect: dish,
        radius: 8.0,
        fill: None,
        stroke: Some(Stroke::new(Color::rgba(0, 0, 0, 80), 1.4)),
    });
    out.push(Shape::Rect {
        rect: dish.inset(1.6),
        radius: 7.0,
        fill: None,
        stroke: Some(Stroke::new(Color::rgba(255, 255, 255, 26), 1.0)),
    });
    let mut dots = Vec::new();
    let (mut gy, mut row) = (pad.y + dy + 10.0, 0);
    while gy < pad.y + pad.h - 8.0 {
        let mut gx = pad.x + 10.0 + if row % 2 == 0 { 0.0 } else { 3.5 };
        while gx < pad.x + pad.w - 8.0 {
            dots.push(Shape::Circle {
                center: Point::new(gx, gy),
                radius: 0.85,
                stroke: None,
                fill: Some(Paint::solid(Color::rgba(0, 0, 0, 42))),
            });
            gx += 7.0;
        }
        gy += 7.0;
        row += 1;
    }
    out.push(Shape::Clip {
        rect: dish,
        radius: 8.0,
        shapes: dots,
    });
    // Borde superior claro y LED de golpe.
    out.push(Shape::Line {
        from: Point::new(pad.x + 9.0, pad.y + dy + 2.0),
        to: Point::new(pad.x + pad.w - 9.0, pad.y + dy + 2.0),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 90), 2.0),
    });
    out.extend(small_led(
        theme,
        Point::new(pad.x + pad.w - 13.0, pad.y + 13.0 + dy),
        4.0,
        color,
        hit,
    ));
    out.push(label(theme, cell, &comp.label));
    out
}
