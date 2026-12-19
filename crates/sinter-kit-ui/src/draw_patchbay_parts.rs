//! Piezas del patchbay: jack (banana o metálico), clavija y cable con
//! catenaria, sombra y brillo según la luz del tema.

use crate::color::Color;
use crate::display::{Anchor, Paint, PathCmd, Point, Shape, Stroke};
use crate::draw_patchbay::{text, JACK_R};
use crate::draw_rotary::jack_hole;
use crate::draw_switches::hex_nut;
use crate::draw_util::{contact_shadow, cylinder, specular_arc};
use crate::patchbay::{cable_controls, PatchPort, PortDir};
use crate::theme::Theme;

/// Un jack: banana de color en west coast; metálico con anillo de señal
/// en el resto. La etiqueta va bajo el jack, la dirección como flecha.
pub(crate) fn jack(theme: &Theme, center: Point, port: &PatchPort, banana: bool) -> Vec<Shape> {
    let color = port.signal.color();
    let mut out = vec![contact_shadow(theme, center, JACK_R + 4.0, JACK_R)];
    if banana {
        out.extend(hex_nut(theme, center, JACK_R + 3.0));
        out.extend(cylinder(theme, center, JACK_R, color));
        out.extend(cylinder(
            theme,
            center,
            JACK_R * 0.58,
            Color::rgb(168, 166, 160),
        ));
        out.extend(jack_hole(center, JACK_R * 0.42));
    } else {
        out.extend(hex_nut(theme, center, JACK_R + 4.0));
        // Anillo de color de señal entre tuerca y boca metálica.
        out.push(Shape::Circle {
            center,
            radius: JACK_R + 0.5,
            fill: Some(Paint::lit(
                center,
                JACK_R,
                theme.light.direction(),
                color.lighten(0.18),
                color.darken(0.34),
            )),
            stroke: Some(Stroke::new(color.darken(0.55), 1.0)),
        });
        out.extend(cylinder(
            theme,
            center,
            JACK_R * 0.72,
            Color::rgb(178, 176, 170),
        ));
        out.extend(jack_hole(center, JACK_R * 0.46));
    }
    out.push(specular_arc(theme, center, JACK_R - 1.5, 1.8));
    let arrow = if port.dir == PortDir::Out {
        "▸"
    } else {
        "◂"
    };
    out.push(text(
        Point::new(center.x, center.y + JACK_R + 15.0),
        &format!("{arrow} {}", port.label),
        10.0,
        theme.label,
        Anchor::Middle,
        true,
    ));
    out
}

/// Curva del cable como path cúbico desplazado (sombra/brillo).
pub(crate) fn cable_path(a: Point, b: Point, dx: f32, dy: f32) -> Vec<PathCmd> {
    let (c1, c2) = cable_controls(a, b);
    let s = |p: Point| Point::new(p.x + dx, p.y + dy);
    vec![PathCmd::Move(s(a)), PathCmd::Cubic(s(c1), s(c2), s(b))]
}

/// Cable enchufado: sombra sobre el panel, cuerpo de color, brillo de la
/// luz del tema y clavijas en ambos extremos.
pub(crate) fn cable(
    theme: &Theme,
    a: Point,
    b: Point,
    color: Color,
    state: CableState,
) -> Vec<Shape> {
    let mut out = Vec::new();
    if state != CableState::Normal {
        let glow = if state == CableState::Selected {
            Color::rgba(255, 255, 255, 150)
        } else {
            theme.accent.with_alpha(150)
        };
        out.push(Shape::Path {
            cmds: cable_path(a, b, 0.0, 0.0),
            fill: None,
            stroke: Some(Stroke::new(glow, 11.0)),
        });
    }
    out.push(Shape::Path {
        cmds: cable_path(a, b, 3.0, 7.0),
        fill: None,
        stroke: Some(Stroke::new(
            Color::rgba(0, 0, 0, (110.0 * theme.relief) as u8),
            6.4,
        )),
    });
    out.push(Shape::Path {
        cmds: cable_path(a, b, 0.0, 0.0),
        fill: None,
        stroke: Some(Stroke::new(color.darken(0.28), 6.6)),
    });
    out.push(Shape::Path {
        cmds: cable_path(a, b, 0.0, 0.0),
        fill: None,
        stroke: Some(Stroke::new(color, 5.0)),
    });
    out.push(Shape::Path {
        cmds: cable_path(a, b, -0.8, -1.5),
        fill: None,
        stroke: Some(Stroke::new(color.lighten(0.42).with_alpha(190), 1.7)),
    });
    for p in [a, b] {
        out.extend(plug(theme, p, color));
    }
    out
}

#[derive(PartialEq, Clone, Copy)]
pub(crate) enum CableState {
    Normal,
    Hover,
    Selected,
}

/// Clavija enchufada sobre el jack: cuerpo de color y punta metálica.
pub(crate) fn plug(theme: &Theme, center: Point, color: Color) -> Vec<Shape> {
    let mut out = vec![Shape::Circle {
        center: Point::new(center.x + 2.0, center.y + 3.5),
        radius: 10.5,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 80))),
        stroke: None,
    }];
    out.extend(cylinder(theme, center, 10.5, color));
    out.push(Shape::Circle {
        center,
        radius: 6.4,
        fill: Some(Paint::lit(
            center,
            6.4,
            theme.light.direction(),
            color.lighten(0.22),
            color.darken(0.3),
        )),
        stroke: Some(Stroke::new(color.darken(0.55), 0.9)),
    });
    out.extend(cylinder(theme, center, 3.2, Color::rgb(190, 188, 182)));
    out.push(specular_arc(theme, center, 9.2, 1.6));
    out
}
