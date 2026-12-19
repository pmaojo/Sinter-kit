//! LED, botón con LED, palanca metálica, selector rotativo y jack.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stop, Stroke};
use crate::draw_util::{contact_shadow, cylinder, label};
use crate::theme::Theme;

pub use crate::draw_rotary::{draw_jack, draw_rotary_switch};

/// LED: lente pequeña con bisel metálico, brillo puntual y halo
/// contenido; apagada se lee cristal oscuro, no un punto de color.
pub fn led_shapes(theme: &Theme, center: Point, r: f32, color: Color, level: f32) -> Vec<Shape> {
    let level = level.clamp(0.0, 1.0);
    let mut out = Vec::new();
    if level > 0.02 {
        // Halo contenido: apenas supera el bisel y cae rápido.
        let halo = r * (1.85 + level * 0.45);
        out.push(Shape::Circle {
            center,
            radius: halo,
            fill: Some(Paint::Radial {
                center,
                radius: halo,
                stops: vec![
                    Stop::new(0.0, color.with_alpha((88.0 * level) as u8)),
                    Stop::new(0.45, color.with_alpha((30.0 * level) as u8)),
                    Stop::new(1.0, color.with_alpha(0)),
                ],
            }),
            stroke: None,
        });
    }
    // Junta oscura y bisel cromado que abraza la lente.
    out.push(Shape::Circle {
        center,
        radius: r * 1.52,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 105))),
        stroke: None,
    });
    out.extend(cylinder(theme, center, r * 1.34, Color::rgb(172, 170, 164)));
    // Lente: apagada oscura translúcida; encendida saturada con
    // núcleo claro, sin teñir lo que la rodea.
    let lens = color.darken(0.78).mix(color, level);
    out.push(Shape::Circle {
        center,
        radius: r,
        fill: Some(Paint::Radial {
            center: Point::new(center.x - r * 0.28, center.y - r * 0.30),
            radius: r * 1.3,
            stops: vec![
                Stop::new(0.0, lens.lighten(0.52 * level + 0.10)),
                Stop::new(0.55, lens),
                Stop::new(1.0, lens.darken(0.48)),
            ],
        }),
        stroke: Some(Stroke::new(color.darken(0.82), 1.0)),
    });
    if level > 0.02 {
        // Núcleo incandescente puntual dentro de la lente.
        out.push(Shape::Circle {
            center: Point::new(center.x - r * 0.12, center.y - r * 0.14),
            radius: r * 0.34,
            fill: Some(Paint::solid(
                color.lighten(0.68).with_alpha((205.0 * level) as u8),
            )),
            stroke: None,
        });
    }
    // Brillo especular puntual del cristal, también apagado.
    out.push(Shape::Circle {
        center: Point::new(center.x - r * 0.40, center.y - r * 0.44),
        radius: (r * 0.17).max(0.8),
        fill: Some(Paint::solid(Color::rgba(255, 255, 255, 205))),
        stroke: None,
    });
    out
}

#[must_use]
pub fn draw_led(theme: &Theme, cell: Rect, comp: &Component, color: Color) -> Vec<Shape> {
    let c = Point::new(cell.center().x, cell.y + 38.0);
    let mut out = vec![contact_shadow(theme, c, 20.0, 14.0)];
    out.extend(led_shapes(theme, c, 11.0, color, comp.value));
    out.push(label(theme, cell, &comp.label));
    out
}

#[must_use]
pub fn draw_bat_toggle(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let on = comp.value >= 0.5;
    let dir = if on { -1.0 } else { 1.0 };
    let pivot = Point::new(cell.center().x, cell.y + 54.0);
    let tip = Point::new(pivot.x, pivot.y + dir * 30.0);
    let steel = Color::rgb(192, 190, 184);
    let mut out = vec![contact_shadow(theme, pivot, 30.0, 22.0)];
    // Sombra de la palanca sobre el panel, opuesta a la luz.
    out.push(Shape::Line {
        from: Point::new(pivot.x + 6.0, pivot.y + 4.0),
        to: Point::new(tip.x + 7.0, tip.y + 5.0),
        stroke: Stroke::new(Color::rgba(0, 0, 0, 66), 9.0),
    });
    // Arandela de montaje, tuerca hexagonal y casquillo roscado.
    out.push(Shape::Circle {
        center: Point::new(pivot.x, pivot.y + 2.0),
        radius: 21.5,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 90))),
        stroke: None,
    });
    out.extend(cylinder(theme, pivot, 19.0, Color::rgb(98, 96, 90)));
    out.extend(hex_nut(theme, pivot, 16.0));
    out.push(Shape::Circle {
        center: pivot,
        radius: 9.8,
        fill: Some(Paint::solid(Color::rgb(20, 20, 20))),
        stroke: Some(Stroke::new(Color::rgba(255, 255, 255, 50), 0.9)),
    });
    out.extend(cylinder(theme, pivot, 8.2, Color::rgb(152, 150, 144)));
    // Palanca cónica corta y gruesa, punta redondeada: nada de antena.
    let (w0, w1) = (7.0, 4.6);
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(Point::new(pivot.x - w0, pivot.y)),
            PathCmd::Line(Point::new(tip.x - w1, tip.y)),
            PathCmd::Quad(
                Point::new(tip.x, tip.y + dir * 6.5),
                Point::new(tip.x + w1, tip.y),
            ),
            PathCmd::Line(Point::new(pivot.x + w0, pivot.y)),
            PathCmd::Close,
        ],
        fill: Some(Paint::Linear {
            from: Point::new(pivot.x - w0, pivot.y),
            to: Point::new(pivot.x + w0, pivot.y),
            stops: vec![
                Stop::new(0.0, steel.darken(0.48)),
                Stop::new(0.34, steel.lighten(0.38)),
                Stop::new(0.58, steel),
                Stop::new(1.0, steel.darken(0.58)),
            ],
        }),
        stroke: Some(Stroke::new(steel.darken(0.66), 1.0)),
    });
    // Filo especular a lo largo de la palanca y brillo en la punta.
    out.push(Shape::Line {
        from: Point::new(pivot.x - 2.2, pivot.y + dir * 3.0),
        to: Point::new(tip.x - 1.7, tip.y - dir * 1.0),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 145), 1.8),
    });
    out.push(Shape::Ellipse {
        center: Point::new(tip.x - 1.6, tip.y + dir * 1.5),
        rx: 2.0,
        ry: 3.0,
        fill: Some(Paint::solid(Color::rgba(255, 255, 255, 92))),
        stroke: None,
    });
    // ON/OFF a la izquierda, lejos de la etiqueta inferior; solo el
    // estado activo se lee con contraste.
    for (txt, y, active) in [("ON", pivot.y - 24.0, on), ("OFF", pivot.y + 28.0, !on)] {
        out.push(Shape::Text {
            pos: Point::new(pivot.x - 28.0, y),
            content: txt.into(),
            size: 9.5,
            color: if active {
                theme.label
            } else {
                theme.label_dim.with_alpha(105)
            },
            anchor: Anchor::End,
            bold: true,
            letter_spacing: 1.2,
        });
    }
    out.push(label(theme, cell, &comp.label));
    out
}

/// Tuerca hexagonal con cada cara sombreada según la luz del tema.
pub fn hex_nut(theme: &Theme, center: Point, r: f32) -> Vec<Shape> {
    let steel = Color::rgb(160, 158, 152);
    let pts: Vec<Point> = (0..6)
        .map(|i| Point::polar(center, r, i as f32 * 60.0 + 30.0))
        .collect();
    let (lx, ly) = theme.light.direction();
    let light_ang = ly.atan2(lx);
    let mut out = Vec::new();
    // Seis facetas centro-arista; brillo por orientación a la luz.
    for i in 0..6 {
        let (a, b) = (pts[i], pts[(i + 1) % 6]);
        let mid = Point::new((a.x + b.x) / 2.0 - center.x, (a.y + b.y) / 2.0 - center.y);
        let facing = 0.5 + 0.5 * (mid.y.atan2(mid.x) - light_ang).cos();
        out.push(Shape::Path {
            cmds: vec![
                PathCmd::Move(center),
                PathCmd::Line(a),
                PathCmd::Line(b),
                PathCmd::Close,
            ],
            fill: Some(Paint::solid(
                steel.darken(0.46).mix(steel.lighten(0.36), facing),
            )),
            stroke: Some(Stroke::new(Color::rgba(0, 0, 0, 78), 0.8)),
        });
    }
    let mut cmds = vec![PathCmd::Move(pts[0])];
    cmds.extend(pts[1..].iter().map(|p| PathCmd::Line(*p)));
    cmds.push(PathCmd::Close);
    out.push(Shape::Path {
        cmds,
        fill: None,
        stroke: Some(Stroke::new(steel.darken(0.66), 1.3)),
    });
    out
}
