//! Interruptor basculante (rocker): paleta inclinada en marco de montaje.

use crate::color::Color;
use crate::component::{Component, RockerModel};
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

fn rr(rect: Rect, radius: f32, fill: Option<Paint>, stroke: Option<Stroke>) -> Shape {
    Shape::Rect {
        rect,
        radius,
        fill,
        stroke,
    }
}

fn hline(x0: f32, x1: f32, y: f32, color: Color, w: f32) -> Shape {
    Shape::Line {
        from: Point::new(x0, y),
        to: Point::new(x1, y),
        stroke: Stroke::new(color, w),
    }
}

/// Mitad de la paleta: la saliente se alarga, aclara y muestra su
/// canto; la hundida se acorta, oscurece y deja hueco en el marco.
#[allow(clippy::too_many_arguments)]
fn paddle_half(
    theme: &Theme,
    x0: f32,
    x1: f32,
    y_edge: f32,
    y_pivot: f32,
    raised: bool,
    top: bool,
    color: Color,
) -> Vec<Shape> {
    let (lx, ly) = theme.light.direction();
    let (y0, y1) = if top {
        (y_edge, y_pivot)
    } else {
        (y_pivot, y_edge)
    };
    let mid = Point::new((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hi, lo) = if raised {
        (color.lighten(0.34), color.darken(0.10))
    } else {
        (color.darken(0.40), color.darken(0.66))
    };
    let mut out = vec![rr(
        Rect::new(x0, y0, x1 - x0, y1 - y0),
        6.0,
        Some(Paint::lit(mid, 30.0, (lx, ly), hi, lo)),
        Some(Stroke::new(color.darken(0.62), 1.2)),
    )];
    // Canto del extremo saliente: banda frontal con filo de luz.
    if raised {
        let band_y = if top { y0 } else { y1 - 5.0 };
        out.push(rr(
            Rect::new(x0 + 1.0, band_y, x1 - x0 - 2.0, 5.0),
            4.0,
            Some(Paint::solid(color.darken(0.28))),
            None,
        ));
        out.push(hline(
            x0 + 6.0,
            x1 - 6.0,
            if top { y0 + 5.5 } else { y1 - 5.5 },
            Color::rgba(255, 255, 255, (150.0 * theme.relief) as u8),
            2.0,
        ));
    } else {
        // Sombra de la mitad hundida contra el fondo del marco.
        out.push(rr(
            Rect::new(x0 + 1.0, y0 + 1.0, x1 - x0 - 2.0, y1 - y0 - 2.0),
            5.0,
            Some(Paint::Linear {
                from: Point::new(mid.x, if top { y0 } else { y1 }),
                to: Point::new(mid.x, mid.y),
                stops: vec![
                    Stop::new(0.0, Color::rgba(0, 0, 0, 145)),
                    Stop::new(1.0, Color::rgba(0, 0, 0, 0)),
                ],
            }),
            None,
        ));
    }
    out
}

/// Dibuja el rocker en su celda; valor >= 0.5 es on. La mitad activa
/// sobresale con luz y su serigrafía se lee; la otra queda hundida
/// en sombra con la serigrafía apenas visible.
#[must_use]
pub fn draw_rocker(theme: &Theme, cell: Rect, comp: &Component, model: RockerModel) -> Vec<Shape> {
    let on = comp.value >= 0.5;
    let color = model.color();
    let cx = cell.center().x;
    let (lx, ly) = theme.light.direction();
    let mut out = vec![contact_shadow(
        theme,
        Point::new(cx, cell.y + 54.0),
        36.0,
        26.0,
    )];
    // Marco de montaje: bisel exterior y hueco negro donde bascula.
    let frame = Rect::new(cx - 34.0, cell.y + 16.0, 68.0, 62.0);
    out.push(rr(
        Rect::new(frame.x, frame.y + 4.0, frame.w, frame.h),
        9.0,
        Some(Paint::solid(Color::rgb(12, 12, 12))),
        Some(Stroke::new(Color::rgb(4, 4, 4), 1.2)),
    ));
    out.push(rr(
        frame,
        9.0,
        Some(Paint::lit(
            frame.center(),
            40.0,
            (lx, ly),
            Color::rgb(58, 56, 53),
            Color::rgb(20, 19, 18),
        )),
        Some(Stroke::new(Color::rgb(6, 6, 6), 1.3)),
    ));
    out.push(rr(
        frame.inset(5.0),
        7.0,
        Some(Paint::solid(Color::rgb(7, 7, 7))),
        Some(Stroke::new(Color::rgba(255, 255, 255, 36), 1.0)),
    ));
    out.push(hline(
        frame.x + 8.0,
        frame.x + frame.w - 8.0,
        frame.y + 2.0,
        Color::rgba(255, 255, 255, 80),
        1.6,
    ));
    // Paleta: pivote central; la mitad saliente es más larga (se
    // acerca al ojo) y la hundida deja hueco negro en su extremo.
    let (x0, x1) = (cx - 27.0, cx + 27.0);
    let pivot_y = cell.y + 47.0;
    let (top_edge, bot_edge) = if on {
        (cell.y + 22.0, cell.y + 68.0)
    } else {
        (cell.y + 26.0, cell.y + 72.0)
    };
    out.extend(paddle_half(
        theme, x0, x1, top_edge, pivot_y, on, true, color,
    ));
    out.extend(paddle_half(
        theme, x0, x1, bot_edge, pivot_y, !on, false, color,
    ));
    // Cresta del pivote: filo claro y sombra inmediata.
    out.push(hline(
        x0 + 4.0,
        x1 - 4.0,
        pivot_y - 1.0,
        Color::rgba(255, 255, 255, 72),
        1.4,
    ));
    out.push(hline(
        x0 + 4.0,
        x1 - 4.0,
        pivot_y + 1.2,
        Color::rgba(0, 0, 0, 130),
        1.8,
    ));
    // Serigrafía: solo el estado activo se lee con contraste.
    for (txt, y, active) in [
        ("ON", (top_edge + pivot_y) / 2.0 + 4.0, on),
        ("OFF", (bot_edge + pivot_y) / 2.0 + 4.0, !on),
    ] {
        out.push(Shape::Text {
            pos: Point::new(cx, y),
            content: txt.into(),
            size: if active { 11.5 } else { 10.0 },
            color: Color::rgba(255, 255, 255, if active { 248 } else { 58 }),
            anchor: Anchor::Middle,
            bold: true,
            letter_spacing: 1.8,
        });
    }
    out.push(label(theme, cell, &comp.label));
    out
}
