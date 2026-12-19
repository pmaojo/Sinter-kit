//! Fader largo con escala dB y medidor LED del mixer strip.

use crate::color::Color;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::mixer::ChannelStrip;
use crate::theme::Theme;

pub(crate) fn fader_and_meter(theme: &Theme, cell: Rect, ch: &ChannelStrip, out: &mut Vec<Shape>) {
    let top = cell.y + 326.0;
    let bottom = cell.y + 542.0;
    let fx = cell.x + 72.0;
    // Escala dB serigrafiada.
    for (frac, text) in [
        (1.0, "+10"),
        (0.75, "0"),
        (0.5, "-10"),
        (0.25, "-24"),
        (0.0, "-inf"),
    ] {
        let y = bottom - frac * (bottom - top);
        out.push(Shape::Line {
            from: Point::new(fx - 20.0, y),
            to: Point::new(fx - 12.0, y),
            stroke: Stroke::new(theme.tick.with_alpha(190), 1.1),
        });
        out.push(Shape::Text {
            pos: Point::new(fx - 23.0, y + 3.0),
            content: text.into(),
            size: 8.5,
            color: theme.label_dim,
            anchor: Anchor::End,
            bold: false,
            letter_spacing: 0.0,
        });
    }
    out.push(Shape::Rect {
        rect: Rect::new(fx - 2.6, top, 5.2, bottom - top),
        radius: 2.6,
        fill: Some(Paint::solid(Color::rgb(12, 11, 13))),
        stroke: Some(Stroke::new(theme.panel_edge, 0.9)),
    });
    // Cap cóncavo con línea de color del canal.
    let cy = bottom - ch.fader.clamp(0.0, 1.0) * (bottom - top);
    let cap = Rect::new(fx - 26.0, cy - 15.0, 52.0, 30.0);
    let (lx, ly) = theme.light.direction();
    out.push(Shape::Rect {
        rect: Rect::new(cap.x, cap.y + 3.0, cap.w, cap.h),
        radius: 4.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 130))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect: cap,
        radius: 4.0,
        fill: Some(Paint::lit(
            cap.center(),
            24.0,
            (lx, ly),
            Color::rgb(176, 178, 182),
            Color::rgb(96, 98, 104),
        )),
        stroke: Some(Stroke::new(Color::rgb(40, 40, 44), 1.0)),
    });
    out.push(Shape::Line {
        from: Point::new(cap.x + 3.0, cy),
        to: Point::new(cap.x + cap.w - 3.0, cy),
        stroke: Stroke::new(ch.color, 2.6),
    });
    // Medidor LED de 18 segmentos con peak hold.
    let mx = cell.x + cell.w - 58.0;
    out.push(Shape::Rect {
        rect: Rect::new(mx - 13.0, top - 6.0, 26.0, bottom - top + 12.0),
        radius: 6.0,
        fill: Some(Paint::solid(Color::rgb(10, 10, 10))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    let segs = 18usize;
    let seg_h = (bottom - top) / segs as f32;
    for i in 0..segs {
        let frac = (i + 1) as f32 / segs as f32;
        let color = if frac > 0.88 {
            Color::rgb(214, 62, 48)
        } else if frac > 0.7 {
            Color::rgb(228, 158, 52)
        } else {
            Color::rgb(74, 186, 96)
        };
        let lit = ch.level >= frac - 0.5 / segs as f32;
        let peak = (ch.peak * segs as f32).ceil() as i32 - 1 == i as i32 && ch.peak > ch.level;
        let y = bottom - (i + 1) as f32 * seg_h + 1.5;
        out.push(Shape::Rect {
            rect: Rect::new(mx - 9.0, y, 18.0, seg_h - 3.0),
            radius: 2.0,
            fill: Some(Paint::solid(if lit || peak {
                color
            } else {
                color.darken(0.78)
            })),
            stroke: None,
        });
    }
}
