//! Selector rotativo y jack con tuerca hexagonal.
use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stop, Stroke};
use crate::draw_switches::hex_nut;
use crate::draw_util::{contact_shadow, cylinder, label, specular_arc};
use crate::theme::Theme;

#[must_use]
pub fn draw_rotary_switch(
    theme: &Theme,
    cell: Rect,
    comp: &Component,
    positions: u8,
) -> Vec<Shape> {
    let n = positions.clamp(2, 12);
    let center = Point::new(cell.center().x, cell.y + 56.0);
    let mut out = vec![contact_shadow(theme, center, 44.0, 36.0)];
    // Marcas y números de posición -135..=+135.
    for i in 0..n {
        let angle = -135.0 + 270.0 * i as f32 / (n - 1) as f32;
        let active = (comp.value * (n - 1) as f32).round() as i32 == i as i32;
        out.push(Shape::Line {
            from: Point::polar(center, 44.0, angle),
            to: Point::polar(center, 52.0, angle),
            stroke: Stroke::new(
                if active { theme.accent } else { theme.tick },
                if active { 2.6 } else { 1.6 },
            ),
        });
        let p = Point::polar(center, 62.0, angle);
        out.push(Shape::Text {
            pos: Point::new(p.x, p.y + 4.0),
            content: format!("{}", i + 1),
            size: 10.5,
            color: if active { theme.label } else { theme.label_dim },
            anchor: Anchor::Middle,
            bold: active,
            letter_spacing: 0.0,
        });
    }
    // Cuerpo tipo chicken-head corto: disco + cresta puntero.
    out.extend(cylinder(theme, center, 34.0, Color::rgb(30, 29, 28)));
    let angle = comp.knob_angle();
    let tip = Point::polar(center, 40.0, angle);
    let back = Point::polar(center, 16.0, angle + 180.0);
    let side = |d: f32| {
        let a = (angle + 90.0).to_radians();
        Point::new(center.x + d * a.sin(), center.y - d * a.cos())
    };
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(back),
            PathCmd::Quad(side(13.0), tip),
            PathCmd::Quad(side(-13.0), back),
            PathCmd::Close,
        ],
        fill: Some(Paint::lit(
            center,
            34.0,
            theme.light.direction(),
            Color::rgb(86, 84, 80),
            Color::rgb(16, 15, 15),
        )),
        stroke: Some(Stroke::new(Color::rgb(8, 8, 8), 1.2)),
    });
    out.push(Shape::Line {
        from: Point::polar(center, 8.0, angle),
        to: Point::polar(center, 36.0, angle),
        stroke: Stroke::new(Color::rgb(244, 242, 236), 3.0),
    });
    out.push(specular_arc(theme, center, 32.5, 2.2));
    out.push(label(theme, cell, &comp.label));
    out
}

#[must_use]
pub fn draw_jack(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let center = Point::new(cell.center().x, cell.y + 44.0);
    let mut out = vec![contact_shadow(theme, center, 32.0, 26.0)];
    out.extend(hex_nut(theme, center, 27.0));
    // Anillo cromado y agujero con profundidad.
    out.extend(cylinder(theme, center, 17.0, Color::rgb(176, 174, 168)));
    out.extend(jack_hole(center, 10.5));
    out.push(label(theme, cell, &comp.label));
    out
}

/// Agujero de jack con profundidad y contacto al fondo, escalable.
pub(crate) fn jack_hole(center: Point, r: f32) -> Vec<Shape> {
    vec![
        Shape::Circle {
            center,
            radius: r,
            fill: Some(Paint::Radial {
                center: Point::new(center.x + r * 0.29, center.y + r * 0.29),
                radius: r * 1.24,
                stops: vec![
                    Stop::new(0.0, Color::rgb(4, 4, 4)),
                    Stop::new(0.8, Color::rgb(12, 12, 12)),
                    Stop::new(1.0, Color::rgb(52, 50, 48)),
                ],
            }),
            stroke: Some(Stroke::new(Color::rgb(20, 20, 20), 1.0)),
        },
        Shape::Ellipse {
            center: Point::new(center.x - r * 0.29, center.y + r * 0.38),
            rx: r * 0.43,
            ry: r * 0.21,
            fill: Some(Paint::solid(Color::rgba(190, 170, 120, 130))),
            stroke: None,
        },
    ]
}
