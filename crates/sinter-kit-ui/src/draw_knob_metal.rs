//! Knobs metálicos y lisos del catálogo, vector con luz del tema.

use crate::color::Color;
use crate::display::{Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_knob::{
    alu_disc, center_of, indicator, knurled_body, sheen, ALU, BLACK, INK, WHITE_LINE,
};
use crate::draw_knob_catalog::{faceted, side_line};
use crate::draw_util::{contact_shadow, tick_ring};
use crate::theme::Theme;

const CHROME: Color = Color::rgb(206, 210, 216);
const BONE: Color = Color::rgb(226, 220, 206);

pub(crate) fn chrome_skirt(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 58.0);
    out.push(contact_shadow(theme, c, 48.0, 44.0));
    // Falda cromada ancha y brillante bajo el cuerpo moleteado.
    out.extend(alu_disc(theme, c, 46.0, CHROME));
    out.extend(knurled_body(theme, c, 29.0, BLACK));
    out.extend(alu_disc(theme, c, 19.0, ALU.darken(0.04)));
    out.push(indicator(c, 4.0, 16.0, angle, INK, 2.2));
    out.extend(side_line(c, angle, 29.5, 44.0, INK.with_alpha(190), 2.2));
}

pub(crate) fn smooth_matte(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 44.0, 5));
    out.push(contact_shadow(theme, c, 40.0, 36.0));
    let (lx, ly) = theme.light.direction();
    // El tema puede imponer color de cuerpo (azul west coast).
    let base = theme.knob_body.unwrap_or(BLACK);
    // Pared lisa: solo gradiente, borde inferior y brillo contenido.
    out.push(Shape::Circle {
        center: Point::new(c.x, c.y + 2.6),
        radius: 36.0,
        fill: Some(Paint::solid(base.darken(0.56))),
        stroke: None,
    });
    out.push(Shape::Circle {
        center: c,
        radius: 36.0,
        fill: Some(Paint::lit(
            c,
            36.0,
            (lx, ly),
            base.lighten(0.34),
            base.darken(0.46),
        )),
        stroke: Some(Stroke::new(base.darken(0.64), 1.1)),
    });
    out.push(Shape::Circle {
        center: c,
        radius: 31.5,
        fill: Some(Paint::lit(
            c,
            31.5,
            (lx, ly),
            base.lighten(0.24),
            base.darken(0.36),
        )),
        stroke: Some(Stroke::new(base.darken(0.50), 0.8)),
    });
    out.push(sheen(theme, c, 34.2, 66, 1.8));
    out.push(indicator(c, 9.0, 29.0, angle, WHITE_LINE, 1.9));
}

pub(crate) fn solid_alu(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 44.0, 5));
    out.push(contact_shadow(theme, c, 40.0, 36.0));
    // Macizo cepillado: pared torneada y cara con reflejo cónico.
    out.extend(knurled_body(theme, c, 36.0, ALU.darken(0.22)));
    out.extend(alu_disc(theme, c, 31.0, ALU.darken(0.02)));
    // Línea grabada: surco oscuro con filo claro al lado de la luz.
    let off = Point::polar(Point::new(0.0, 0.0), 1.1, angle + 90.0);
    out.push(Shape::Line {
        from: Point::new(
            Point::polar(c, 6.0, angle).x + off.x,
            Point::polar(c, 6.0, angle).y + off.y,
        ),
        to: Point::new(
            Point::polar(c, 28.5, angle).x + off.x,
            Point::polar(c, 28.5, angle).y + off.y,
        ),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 120), 1.1),
    });
    out.push(indicator(c, 6.0, 28.5, angle, INK, 2.3));
}

pub(crate) fn alu_skirt_triangle(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 58.0);
    out.push(contact_shadow(theme, c, 47.0, 43.0));
    out.extend(alu_disc(theme, c, 45.0, ALU.darken(0.14)));
    out.extend(knurled_body(theme, c, 28.0, ALU.darken(0.30)));
    out.extend(alu_disc(theme, c, 21.5, ALU.darken(0.02)));
    out.push(indicator(c, 4.0, 18.0, angle, INK, 2.0));
    // Triángulo índice grabado en la falda, punta hacia fuera.
    let tip = Point::polar(c, 43.5, angle);
    let base = Point::polar(c, 33.0, angle);
    let perp = Point::polar(Point::new(0.0, 0.0), 5.6, angle + 90.0);
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(tip),
            PathCmd::Line(Point::new(base.x + perp.x, base.y + perp.y)),
            PathCmd::Line(Point::new(base.x - perp.x, base.y - perp.y)),
            PathCmd::Close,
        ],
        fill: Some(Paint::solid(INK.with_alpha(225))),
        stroke: Some(Stroke::new(Color::rgba(255, 255, 255, 90), 0.8)),
    });
}

pub(crate) fn knurled_metal_slot(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 44.0, 5));
    out.push(contact_shadow(theme, c, 40.0, 36.0));
    // Moleteado total: el cuerpo entero es agarre metálico.
    out.extend(knurled_body(theme, c, 36.5, ALU.darken(0.26)));
    out.extend(alu_disc(theme, c, 30.0, ALU.darken(0.10)));
    // Ranura diametral profunda con filo inferior claro.
    let a = Point::polar(c, 27.5, angle + 180.0);
    let b = Point::polar(c, 27.5, angle);
    out.push(Shape::Line {
        from: Point::new(a.x, a.y + 1.6),
        to: Point::new(b.x, b.y + 1.6),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 110), 2.0),
    });
    out.push(Shape::Line {
        from: a,
        to: b,
        stroke: Stroke::new(ALU.darken(0.62), 5.2),
    });
    out.push(Shape::Circle {
        center: Point::polar(c, 23.5, angle),
        radius: 2.6,
        fill: Some(Paint::solid(INK)),
        stroke: None,
    });
}

pub(crate) fn bone_faceted(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 44.0, 5));
    out.push(contact_shadow(theme, c, 40.0, 36.0));
    // Blanco hueso facetado, mate, línea oscura.
    out.extend(faceted(theme, c, angle, 36.0, 6.0, 5.0, BONE.darken(0.16)));
    out.push(indicator(c, 6.0, 29.5, angle, INK, 2.3));
}
