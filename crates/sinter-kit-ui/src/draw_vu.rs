//! VU doble clásico: cara crema, bisel negro, zona roja, aguja con
//! contrapeso. Dibujado desde cero; la escala sigue la tabla de balística.

use crate::ballistics::vu_to_position;
use crate::color::Color;
use crate::component::Component;
use crate::display::{ring_sector, Anchor, Paint, Point, Rect, Shape, Stop, Stroke, Texture};
use crate::draw_util::{contact_shadow, label, screw};
use crate::theme::Theme;

const CREAM: Color = Color::rgb(246, 236, 205);
const INK: Color = Color::rgb(40, 36, 30);
const RED: Color = Color::rgb(190, 44, 36);
const BEZEL: Color = Color::rgb(22, 21, 23);

/// Posición de aguja 0..=1 → ángulo -42°..=+42°.
fn needle_angle(position: f32) -> f32 {
    -42.0 + position.clamp(-0.02, 1.03) * 84.0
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
    out.push(Shape::Rect {
        rect: bezel,
        radius: 12.0,
        fill: Some(Paint::lit(
            bezel.center(),
            bezel.w * 0.55,
            (lx, ly),
            BEZEL.lighten(0.35),
            BEZEL.darken(0.35),
        )),
        stroke: Some(Stroke::new(BEZEL.darken(0.6), 1.6)),
    });
    // Brillo del bisel superior.
    out.push(Shape::Line {
        from: Point::new(bezel.x + 14.0, bezel.y + 3.0),
        to: Point::new(bezel.x + bezel.w - 14.0, bezel.y + 3.0),
        stroke: Stroke::new(Color::rgba(255, 255, 255, (90.0 * theme.relief) as u8), 1.8),
    });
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

fn face_shapes(theme: &Theme, face: Rect, position: f32, channel: &str) -> Vec<Shape> {
    let mut inner = Vec::new();
    // Cara crema con papel procedural y viñeta cálida.
    inner.push(Shape::Rect {
        rect: face,
        radius: 7.0,
        fill: Some(Paint::Textured(Texture::Paper { base: CREAM })),
        stroke: Some(Stroke::new(CREAM.darken(0.45), 1.2)),
    });
    inner.push(Shape::Rect {
        rect: face,
        radius: 7.0,
        fill: Some(Paint::Radial {
            center: Point::new(face.center().x, face.y + face.h * 0.35),
            radius: face.w * 0.85,
            stops: vec![
                Stop::new(0.0, Color::rgba(255, 252, 235, 70)),
                Stop::new(0.75, Color::rgba(210, 180, 120, 0)),
                Stop::new(1.0, Color::rgba(160, 120, 70, 55)),
            ],
        }),
        stroke: None,
    });
    let pivot = Point::new(face.center().x, face.y + face.h - 16.0);
    let r_scale = face.h * 0.64;
    // Arco de escala y zona roja desde 0 VU.
    inner.push(Shape::Path {
        cmds: crate::display::arc_path(pivot, r_scale, needle_angle(0.0), needle_angle(1.0)),
        fill: None,
        stroke: Some(Stroke::new(INK, 1.6)),
    });
    inner.push(Shape::Path {
        cmds: ring_sector(
            pivot,
            r_scale - 4.5,
            r_scale + 1.5,
            needle_angle(vu_to_position(0.0)),
            needle_angle(1.0),
        ),
        fill: Some(Paint::solid(RED)),
        stroke: None,
    });
    // Marcas y números de la cara clásica.
    for (db, text) in [
        (-20.0, "20"),
        (-10.0, "10"),
        (-7.0, "7"),
        (-5.0, "5"),
        (-3.0, "3"),
        (-2.0, "2"),
        (-1.0, "1"),
        (0.0, "0"),
        (1.0, "1"),
        (3.0, "3"),
    ] {
        let a = needle_angle(vu_to_position(db));
        let color = if db >= 0.0 { RED } else { INK };
        inner.push(Shape::Line {
            from: Point::polar(pivot, r_scale - 7.0, a),
            to: Point::polar(pivot, r_scale, a),
            stroke: Stroke::new(color, 1.7),
        });
        let p = Point::polar(pivot, r_scale + 11.0, a);
        inner.push(Shape::Text {
            pos: Point::new(p.x, p.y + 4.0),
            content: text.into(),
            size: 10.5,
            color,
            anchor: Anchor::Middle,
            bold: true,
            letter_spacing: 0.0,
        });
    }
    // Logo VU y canal.
    inner.push(Shape::Text {
        pos: Point::new(face.center().x, face.y + face.h * 0.52),
        content: "VU".into(),
        size: 17.0,
        color: INK,
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: 2.0,
    });
    inner.push(Shape::Text {
        pos: Point::new(face.x + 14.0, face.y + face.h - 10.0),
        content: channel.into(),
        size: 10.0,
        color: INK.with_alpha(170),
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: 0.0,
    });
    // Aguja con contrapeso y sombra suave sobre la cara.
    let a = needle_angle(position);
    let tip = Point::polar(pivot, r_scale + 4.0, a);
    let tail = Point::polar(pivot, 13.0, a + 180.0);
    inner.push(Shape::Line {
        from: Point::new(tail.x + 2.0, tail.y + 2.5),
        to: Point::new(tip.x + 2.0, tip.y + 2.5),
        stroke: Stroke::new(Color::rgba(90, 70, 40, 70), 2.2),
    });
    inner.push(Shape::Line {
        from: tail,
        to: tip,
        stroke: Stroke::new(Color::rgb(24, 22, 20), 2.0),
    });
    // Buje y tornillo inferior.
    inner.push(Shape::Circle {
        center: pivot,
        radius: 6.5,
        fill: Some(Paint::solid(Color::rgb(52, 48, 44))),
        stroke: Some(Stroke::new(Color::rgb(20, 18, 16), 1.0)),
    });
    inner.extend(screw(
        theme,
        Point::new(face.center().x, face.y + face.h - 7.0),
        3.4,
    ));
    vec![Shape::Clip {
        rect: face,
        radius: 7.0,
        shapes: inner,
    }]
}
