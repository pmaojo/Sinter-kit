//! Knobs cónicos, con alas y estrechos del catálogo, vector con luz del tema.

use crate::color::Color;
use crate::display::{Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_knob::{alu_disc, center_of, indicator, sheen, ALU, BLACK, INK, WHITE_LINE};
use crate::draw_knob_catalog::{ribbed_wall, side_line};
use crate::draw_util::{contact_shadow, tick_ring};
use crate::theme::Theme;

pub(crate) fn conical_skirt_alu(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 58.0);
    out.push(contact_shadow(theme, c, 47.0, 43.0));
    // Falda cónica estriada: estrías radiales largas hacia el borde.
    out.extend(ribbed_wall(theme, c, 45.0, BLACK, 60, 15.0));
    out.extend(alu_disc(theme, c, 30.5, ALU.darken(0.06)));
    out.push(indicator(c, 5.0, 26.5, angle, INK, 2.4));
    out.extend(side_line(c, angle, 31.0, 43.5, WHITE_LINE, 2.6));
}

pub(crate) fn winged(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.push(contact_shadow(theme, c, 46.0, 40.0));
    let (lx, ly) = theme.light.direction();
    // Dos alas laterales de agarre perpendiculares al indicador.
    for side in [90.0, -90.0] {
        let a = angle + side;
        let pts = [
            Point::polar(c, 24.0, a - 34.0),
            Point::polar(c, 45.0, a - 18.0),
            Point::polar(c, 48.0, a),
            Point::polar(c, 45.0, a + 18.0),
            Point::polar(c, 24.0, a + 34.0),
        ];
        let mut cmds: Vec<PathCmd> = pts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if i == 0 {
                    PathCmd::Move(*p)
                } else {
                    PathCmd::Line(*p)
                }
            })
            .collect();
        cmds.push(PathCmd::Close);
        out.push(Shape::Path {
            cmds,
            fill: Some(Paint::lit(
                c,
                46.0,
                (lx, ly),
                BLACK.lighten(0.42),
                BLACK.darken(0.36),
            )),
            stroke: Some(Stroke::new(BLACK.lighten(0.30), 1.2)),
        });
        out.push(Shape::Line {
            from: Point::polar(c, 30.0, a),
            to: Point::polar(c, 45.5, a),
            stroke: Stroke::new(Color::rgba(255, 255, 255, 52), 2.4),
        });
    }
    out.extend(ribbed_wall(theme, c, 30.0, BLACK, 48, 5.5));
    out.push(Shape::Circle {
        center: c,
        radius: 24.0,
        fill: Some(Paint::lit(
            c,
            24.0,
            (lx, ly),
            BLACK.lighten(0.18),
            BLACK.darken(0.32),
        )),
        stroke: Some(Stroke::new(BLACK.darken(0.54), 0.9)),
    });
    out.push(sheen(theme, c, 22.6, 44, 1.3));
    out.push(indicator(c, 5.0, 26.0, angle, WHITE_LINE, 2.6));
}

pub(crate) fn ribbed_silver_top(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 54.0);
    out.extend(tick_ring(theme, c, 36.0, 5));
    out.push(contact_shadow(theme, c, 31.0, 30.0));
    // Estrecho y alto: pared estriada profunda, tapa plateada.
    out.extend(ribbed_wall(theme, c, 27.0, BLACK, 44, 7.0));
    out.extend(alu_disc(theme, c, 20.0, ALU));
    out.extend(side_line(c, angle, 6.0, 26.0, WHITE_LINE, 3.0));
}
