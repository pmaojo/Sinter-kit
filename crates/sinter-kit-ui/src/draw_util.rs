//! Ayudantes de dibujo compartidos: sombra, escala, tornillo, etiqueta.

use crate::color::Color;
use crate::display::{arc_path, Anchor, Paint, PathCmd, Point, Rect, Shape, Stop, Stroke};
use crate::theme::Theme;

/// Sombra de contacto desplazada en contra de la luz del tema.
#[must_use]
pub fn contact_shadow(theme: &Theme, center: Point, rx: f32, ry: f32) -> Shape {
    let (lx, ly) = theme.light.direction();
    let d = 5.0 * theme.relief;
    Shape::Shadow {
        center: Point::new(center.x - lx * d, center.y - ly * d + 3.0),
        rx,
        ry,
        alpha: theme.shadow_alpha,
    }
}

/// Anillo de marcas -135°..=+135° alrededor de un knob.
#[must_use]
pub fn tick_ring(theme: &Theme, center: Point, radius: f32, major_every: usize) -> Vec<Shape> {
    let mut shapes = Vec::new();
    for i in 0..=20usize {
        let angle = -135.0 + i as f32 * 13.5;
        let major = i % major_every.max(1) == 0;
        let len = if major { 7.5 } else { 5.5 };
        shapes.push(Shape::Line {
            from: Point::polar(center, radius, angle),
            to: Point::polar(center, radius + len, angle),
            stroke: Stroke::new(theme.tick, if major { 1.9 } else { 1.15 }),
        });
    }
    shapes
}

/// Tornillo de panel con ranura orientada según la luz (consistente).
#[must_use]
pub fn screw(theme: &Theme, center: Point, radius: f32) -> Vec<Shape> {
    let (lx, ly) = theme.light.direction();
    let base = theme.screw;
    let hi = base.lighten(0.45 * theme.light.intensity);
    let lo = base.darken(0.45);
    let slot_angle = theme.light.angle_deg + 35.0;
    vec![
        Shape::Circle {
            center,
            radius,
            fill: Some(Paint::lit(center, radius, (lx, ly), hi, lo)),
            stroke: Some(Stroke::new(base.darken(0.55), 1.0)),
        },
        Shape::Line {
            from: Point::polar(center, radius * 0.72, slot_angle),
            to: Point::polar(center, radius * 0.72, slot_angle + 180.0),
            stroke: Stroke::new(base.darken(0.6), radius * 0.28),
        },
        Shape::Circle {
            center: Point::new(center.x + lx * radius * 0.4, center.y + ly * radius * 0.4),
            radius: radius * 0.22,
            fill: Some(Paint::solid(Color::rgba(255, 255, 255, 90))),
            stroke: None,
        },
    ]
}

/// Etiqueta serigrafiada bajo un componente.
#[must_use]
pub fn label(theme: &Theme, cell: Rect, text: &str) -> Shape {
    Shape::Text {
        pos: Point::new(cell.center().x, cell.y + cell.h - 6.0),
        content: text.into(),
        size: theme.label_size,
        color: theme.label,
        anchor: Anchor::Middle,
        bold: theme.label_size >= 12.0,
        letter_spacing: if theme.label_size < 12.0 { 0.3 } else { 1.6 },
    }
}

/// Reflejo especular: arco claro en el borde hacia la luz.
#[must_use]
pub fn specular_arc(theme: &Theme, center: Point, radius: f32, width: f32) -> Shape {
    let mid = theme.light.angle_deg + 90.0;
    Shape::Path {
        cmds: arc_path(center, radius, mid - 55.0, mid + 55.0),
        fill: None,
        stroke: Some(Stroke::new(
            Color::rgba(
                255,
                255,
                255,
                (140.0 * theme.light.intensity * theme.relief) as u8,
            ),
            width,
        )),
    }
}

/// Cuerpo cilíndrico con luz del tema: gradiente + borde inferior oscuro.
#[must_use]
pub fn cylinder(theme: &Theme, center: Point, radius: f32, base: Color) -> Vec<Shape> {
    let (lx, ly) = theme.light.direction();
    let hi = base.lighten(0.38 * theme.light.intensity * theme.relief);
    let lo = base.darken(0.5 * theme.relief + 0.1);
    vec![
        Shape::Circle {
            center,
            radius,
            fill: Some(Paint::lit(center, radius, (lx, ly), hi, lo)),
            stroke: Some(Stroke::new(base.darken(0.65), 1.2)),
        },
        specular_arc(theme, center, radius - 1.5, 2.4),
    ]
}

/// Disco de aluminio cepillado: radial + cuñas de reflejo cónico fijas a la luz.
#[must_use]
pub fn brushed_disc(theme: &Theme, center: Point, radius: f32, base: Color) -> Vec<Shape> {
    let mut shapes = vec![Shape::Circle {
        center,
        radius,
        fill: Some(Paint::Radial {
            center,
            radius,
            stops: vec![
                Stop::new(0.0, base.lighten(0.14)),
                Stop::new(0.7, base),
                Stop::new(1.0, base.darken(0.16)),
            ],
        }),
        stroke: Some(Stroke::new(base.darken(0.5), 1.0)),
    }];
    // Reflejo cónico: dos cuñas claras opuestas, orientadas por la luz y
    // fijas en el panel (no giran con el knob, como en el metal real).
    let mid = theme.light.angle_deg + 90.0;
    for offset in [0.0, 180.0] {
        let mut cmds = vec![PathCmd::Move(center)];
        cmds.extend(arc_path(
            center,
            radius * 0.96,
            mid + offset - 34.0,
            mid + offset + 34.0,
        ));
        cmds.push(PathCmd::Close);
        shapes.push(Shape::Path {
            cmds,
            fill: Some(Paint::solid(Color::rgba(
                255,
                255,
                255,
                (22.0 * theme.light.intensity * theme.relief) as u8,
            ))),
            stroke: None,
        });
    }
    // Anillos concéntricos de cepillado.
    for i in 1..=6 {
        shapes.push(Shape::Circle {
            center,
            radius: radius * i as f32 / 7.0,
            fill: None,
            stroke: Some(Stroke::new(Color::rgba(0, 0, 0, 7), 0.6)),
        });
    }
    shapes
}
