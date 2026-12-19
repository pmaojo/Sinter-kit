//! VU doble clásico: cara crema, bisel con canto, escala -20..+3 legible
//! (el +1/+2 llevan tick sin número: a esa compresión solaparían), zona
//! roja desde 0, aguja fina ahusada con contrapeso. Desde cero, una luz.

use crate::ballistics::vu_to_position;
use crate::color::Color;
use crate::component::Component;
use crate::display::{
    arc_path, ring_sector, Anchor, Paint, PathCmd, Point, Rect, Shape, Stop, Stroke,
};
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

const CREAM: Color = Color::rgb(243, 231, 199);
const INK: Color = Color::rgb(43, 39, 33);
const RED: Color = Color::rgb(186, 42, 34);
const BEZEL: Color = Color::rgb(24, 23, 25);

/// Posición de aguja 0..=1 → ángulo -46°..=+46° (arco ancho: legibilidad).
fn needle_angle(position: f32) -> f32 {
    -46.0 + position.clamp(-0.02, 1.03) * 92.0
}

/// Dibuja el VU doble en su celda; value/value_r son posiciones de aguja.
#[must_use]
pub fn draw_vu_twin(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let bezel = Rect::new(cell.x + 2.0, cell.y + 4.0, cell.w - 4.0, cell.h - 30.0);
    let mut out = vec![contact_shadow(
        theme,
        bezel.center(),
        bezel.w * 0.5,
        bezel.h * 0.52,
    )];
    let (lx, ly) = theme.light.direction();
    // Canto exterior: pared inferior oscura y cara del bisel con luz.
    out.push(Shape::Rect {
        rect: Rect::new(bezel.x, bezel.y + 2.5, bezel.w, bezel.h),
        radius: 12.0,
        fill: Some(Paint::solid(BEZEL.darken(0.55))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect: bezel,
        radius: 12.0,
        fill: Some(Paint::lit(
            bezel.center(),
            bezel.w * 0.55,
            (lx, ly),
            BEZEL.lighten(0.30),
            BEZEL.darken(0.30),
        )),
        stroke: Some(Stroke::new(BEZEL.darken(0.65), 1.4)),
    });
    // Filo superior hacia la luz y sombra del canto inferior.
    for (dy, color, w) in [
        (2.2, Color::rgba(255, 255, 255, 70), 1.4),
        (bezel.h - 2.2, Color::rgba(0, 0, 0, 110), 1.6),
    ] {
        out.push(Shape::Line {
            from: Point::new(bezel.x + 16.0, bezel.y + dy),
            to: Point::new(bezel.x + bezel.w - 16.0, bezel.y + dy),
            stroke: Stroke::new(color, w),
        });
    }
    let face_w = (bezel.w - 26.0) / 2.0;
    for (i, pos) in [comp.value, comp.value_r].iter().enumerate() {
        let face = Rect::new(
            bezel.x + 9.0 + i as f32 * (face_w + 8.0),
            bezel.y + 9.0,
            face_w,
            bezel.h - 18.0,
        );
        out.extend(face_shapes(
            theme,
            face,
            *pos,
            if i == 0 { "L" } else { "R" },
        ));
    }
    out.push(label(theme, cell, &comp.label));
    out
}

fn text(pos: Point, content: &str, size: f32, color: Color, spacing: f32) -> Shape {
    Shape::Text {
        pos,
        content: content.into(),
        size,
        color,
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: spacing,
    }
}

fn face_shapes(theme: &Theme, face: Rect, position: f32, channel: &str) -> Vec<Shape> {
    let (lx, ly) = theme.light.direction();
    // Hueco del bisel: la cara va hundida respecto al marco.
    let mut out = vec![Shape::Rect {
        rect: face.inset(-2.5),
        radius: 8.0,
        fill: Some(Paint::solid(Color::rgb(12, 11, 12))),
        stroke: None,
    }];
    let mut inner = Vec::new();
    inner.push(Shape::Rect {
        rect: face,
        radius: 6.0,
        fill: Some(Paint::lit(
            face.center(),
            face.w * 0.62,
            (lx, ly),
            CREAM.lighten(0.10),
            CREAM.darken(0.10),
        )),
        stroke: None,
    });
    // Viñeta cálida sutil en los bordes del papel.
    inner.push(Shape::Rect {
        rect: face,
        radius: 6.0,
        fill: Some(Paint::Radial {
            center: Point::new(face.center().x, face.y + face.h * 0.38),
            radius: face.w * 0.82,
            stops: vec![
                Stop::new(0.0, Color::rgba(255, 252, 238, 46)),
                Stop::new(0.72, Color::rgba(214, 186, 128, 0)),
                Stop::new(1.0, Color::rgba(150, 112, 62, 52)),
            ],
        }),
        stroke: None,
    });
    let pivot = Point::new(face.center().x, face.y + face.h - 15.0);
    let r = face.h * 0.645; // radio de la escala
                            // Arco fino y zona roja como banda bajo el arco, desde 0 VU.
    inner.push(Shape::Path {
        cmds: arc_path(pivot, r, needle_angle(0.0), needle_angle(1.0)),
        fill: None,
        stroke: Some(Stroke::new(INK, 1.25)),
    });
    inner.push(Shape::Path {
        cmds: ring_sector(
            pivot,
            r - 4.6,
            r - 1.2,
            needle_angle(vu_to_position(0.0)),
            needle_angle(1.0),
        ),
        fill: Some(Paint::solid(RED)),
        stroke: None,
    });
    // Ticks menores sin número (incl. +1 y +2 en rojo).
    for db in [-15.0, 1.0, 2.0] {
        let a = needle_angle(vu_to_position(db));
        inner.push(Shape::Line {
            from: Point::polar(pivot, r - 4.6, a),
            to: Point::polar(pivot, r, a),
            stroke: Stroke::new(if db >= 0.0 { RED } else { INK }, 1.1),
        });
    }
    // Marcas mayores con número, signo incluido, sin solape a 92° de arco.
    for (db, txt) in [
        (-20.0, "-20"),
        (-10.0, "-10"),
        (-7.0, "7"),
        (-5.0, "5"),
        (-3.0, "3"),
        (-2.0, "2"),
        (-1.0, "1"),
        (0.0, "0"),
        (3.0, "+3"),
    ] {
        let a = needle_angle(vu_to_position(db));
        let color = if db >= 0.0 { RED } else { INK };
        inner.push(Shape::Line {
            from: Point::polar(pivot, if db >= 0.0 { r - 4.6 } else { r - 7.5 }, a),
            to: Point::polar(pivot, r + 0.6, a),
            stroke: Stroke::new(color, 1.45),
        });
        let p = Point::polar(pivot, r + 10.5, a);
        inner.push(text(Point::new(p.x, p.y + 3.4), txt, 9.8, color, 0.0));
    }
    inner.push(text(
        Point::new(face.center().x, face.y + face.h * 0.56),
        "VU",
        15.5,
        INK,
        2.5,
    ));
    inner.push(text(
        Point::new(face.x + 13.0, face.y + face.h - 9.0),
        channel,
        9.5,
        INK.with_alpha(165),
        0.0,
    ));
    inner.push(text(
        Point::new(face.x + face.w - 15.0, face.y + face.h - 9.0),
        "dB",
        8.0,
        INK.with_alpha(130),
        0.0,
    ));
    // Aguja ahusada con contrapeso, sombra desplazada en contra de la luz.
    let a = needle_angle(position);
    let needle = |dx: f32, dy: f32| {
        let tip = Point::polar(pivot, r + 3.0, a);
        let base = Point::polar(pivot, 2.0, a);
        let (s, c) = (a.to_radians().sin(), a.to_radians().cos());
        let off = |p: Point, w: f32| Point::new(p.x + c * w + dx, p.y + s * w + dy);
        vec![
            PathCmd::Move(off(tip, 0.35)),
            PathCmd::Line(off(base, 1.15)),
            PathCmd::Line(off(base, -1.15)),
            PathCmd::Line(off(tip, -0.35)),
            PathCmd::Close,
        ]
    };
    inner.push(Shape::Path {
        cmds: needle(-lx * 2.2, 2.6),
        fill: Some(Paint::solid(Color::rgba(96, 74, 42, 66))),
        stroke: None,
    });
    let tail = Point::polar(pivot, 9.0, a + 180.0);
    inner.push(Shape::Line {
        from: tail,
        to: Point::polar(pivot, 1.0, a),
        stroke: Stroke::new(Color::rgb(28, 25, 22), 2.4),
    });
    inner.push(Shape::Circle {
        center: tail,
        radius: 2.6,
        fill: Some(Paint::lit(
            tail,
            2.6,
            (lx, ly),
            Color::rgb(86, 80, 74),
            Color::rgb(30, 28, 26),
        )),
        stroke: Some(Stroke::new(Color::rgb(18, 16, 15), 0.8)),
    });
    inner.push(Shape::Path {
        cmds: needle(0.0, 0.0),
        fill: Some(Paint::solid(Color::rgb(26, 24, 22))),
        stroke: None,
    });
    // Buje con luz y punto de brillo.
    inner.push(Shape::Circle {
        center: pivot,
        radius: 5.4,
        fill: Some(Paint::lit(
            pivot,
            5.4,
            (lx, ly),
            Color::rgb(96, 90, 82),
            Color::rgb(32, 30, 28),
        )),
        stroke: Some(Stroke::new(Color::rgb(16, 15, 14), 0.9)),
    });
    inner.push(Shape::Circle {
        center: Point::new(pivot.x + lx * 1.8, pivot.y + ly * 1.8),
        radius: 1.5,
        fill: Some(Paint::solid(Color::rgba(255, 255, 255, 95))),
        stroke: None,
    });
    // Sombra interior del hueco (arriba) y cristal: velo diagonal tenue.
    inner.push(Shape::Rect {
        rect: Rect::new(face.x, face.y, face.w, 7.0),
        radius: 6.0,
        fill: Some(Paint::Linear {
            from: Point::new(face.x, face.y),
            to: Point::new(face.x, face.y + 7.0),
            stops: vec![
                Stop::new(0.0, Color::rgba(40, 30, 18, 74)),
                Stop::new(1.0, Color::rgba(40, 30, 18, 0)),
            ],
        }),
        stroke: None,
    });
    inner.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(Point::new(face.x + face.w * 0.08, face.y + face.h)),
            PathCmd::Line(Point::new(face.x + face.w * 0.52, face.y)),
            PathCmd::Line(Point::new(face.x + face.w * 0.78, face.y)),
            PathCmd::Line(Point::new(face.x + face.w * 0.34, face.y + face.h)),
            PathCmd::Close,
        ],
        fill: Some(Paint::solid(Color::rgba(255, 255, 255, 20))),
        stroke: None,
    });
    out.push(Shape::Clip {
        rect: face,
        radius: 6.0,
        shapes: inner,
    });
    out
}
