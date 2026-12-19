//! Interruptor balancín (rocker): paleta de color que bascula on/off.

use crate::color::Color;
use crate::component::{Component, RockerModel};
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

/// Dibuja el rocker en su celda; valor >= 0.5 es on.
#[must_use]
pub fn draw_rocker(theme: &Theme, cell: Rect, comp: &Component, model: RockerModel) -> Vec<Shape> {
    let on = comp.value >= 0.5;
    let color = model.color();
    let cx = cell.center().x;
    let mut out = vec![contact_shadow(
        theme,
        Point::new(cx, cell.y + 52.0),
        34.0,
        24.0,
    )];
    // Hueco del panel donde bascula la paleta.
    out.push(Shape::Rect {
        rect: Rect::new(cx - 34.0, cell.y + 24.0, 68.0, 46.0),
        radius: 8.0,
        fill: Some(Paint::solid(Color::rgb(10, 10, 10))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
    // Inclinación: on levanta el borde superior y hunde el inferior.
    let (top_dy, bot_dy) = if on { (-4.0, 3.0) } else { (3.0, -4.0) };
    let (x0, x1) = (cx - 30.0, cx + 30.0);
    let (yt, yb) = (cell.y + 29.0 + top_dy, cell.y + 65.0 + bot_dy);
    let (lx, ly) = theme.light.direction();
    let face = Paint::lit(
        Point::new(cx, (yt + yb) / 2.0),
        34.0,
        (lx, ly),
        color.lighten(if on { 0.34 } else { 0.16 }),
        color.darken(if on { 0.22 } else { 0.42 }),
    );
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(Point::new(x0 + 5.0, yt)),
            PathCmd::Line(Point::new(x1 - 5.0, yt)),
            PathCmd::Quad(Point::new(x1, yt), Point::new(x1, yt + 6.0)),
            PathCmd::Line(Point::new(x1, yb - 6.0)),
            PathCmd::Quad(Point::new(x1, yb), Point::new(x1 - 5.0, yb)),
            PathCmd::Line(Point::new(x0 + 5.0, yb)),
            PathCmd::Quad(Point::new(x0, yb), Point::new(x0, yb - 6.0)),
            PathCmd::Line(Point::new(x0, yt + 6.0)),
            PathCmd::Quad(Point::new(x0, yt), Point::new(x0 + 5.0, yt)),
            PathCmd::Close,
        ],
        fill: Some(face),
        stroke: Some(Stroke::new(color.darken(0.6), 1.3)),
    });
    // Filo claro en el borde levantado y sombra en el hundido.
    let raised_y = if on { yt + 2.0 } else { yb - 2.0 };
    let sunk_y = if on { yb - 2.0 } else { yt + 2.0 };
    out.push(Shape::Line {
        from: Point::new(x0 + 6.0, raised_y),
        to: Point::new(x1 - 6.0, raised_y),
        stroke: Stroke::new(
            Color::rgba(255, 255, 255, (150.0 * theme.relief) as u8),
            2.2,
        ),
    });
    out.push(Shape::Line {
        from: Point::new(x0 + 6.0, sunk_y),
        to: Point::new(x1 - 6.0, sunk_y),
        stroke: Stroke::new(Color::rgba(0, 0, 0, 120), 2.6),
    });
    // Cresta central de basculación y marca blanca en el lado on.
    let mid_y = (yt + yb) / 2.0;
    out.push(Shape::Line {
        from: Point::new(x0 + 5.0, mid_y),
        to: Point::new(x1 - 5.0, mid_y),
        stroke: Stroke::new(color.darken(0.38), 1.4),
    });
    out.push(Shape::Line {
        from: Point::new(cx - 9.0, yt + 8.0),
        to: Point::new(cx + 9.0, yt + 8.0),
        stroke: Stroke::new(Color::rgba(255, 255, 255, if on { 235 } else { 110 }), 2.6),
    });
    out.push(Shape::Text {
        pos: Point::new(cx, cell.y + 18.0),
        content: if on { "ON" } else { "OFF" }.into(),
        size: 9.5,
        color: theme.label_dim,
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: 1.4,
    });
    out.push(label(theme, cell, &comp.label));
    out
}
