//! Cap de fader cóncavo/chunky con canto y surco.
use crate::color::Color;
use crate::display::{Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_fader::{ribs, vgrad, BLACK, CAP_GRAY};
use crate::draw_util::contact_shadow;
use crate::theme::Theme;

/// Cap cóncavo de mezclador o chunky con franja de color, en (cx, cy).
pub(crate) fn cap(
    theme: &Theme,
    cx: f32,
    cy: f32,
    w: f32,
    color_line: Option<Color>,
    out: &mut Vec<Shape>,
) {
    let h = w * 0.60;
    out.push(contact_shadow(
        theme,
        Point::new(cx, cy + 2.0),
        w * 0.52,
        h * 0.5,
    ));
    let rect = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
    // Pared inferior: el canto que da altura al cap.
    out.push(Shape::Rect {
        rect: Rect::new(rect.x, rect.y + 2.4, w, h),
        radius: 5.0,
        fill: Some(Paint::solid(Color::rgb(16, 15, 17))),
        stroke: None,
    });
    let mut inner = Vec::new();
    match color_line {
        None => {
            // Dos planos inclinados hacia el surco central (cóncavo).
            inner.push(Shape::Rect {
                rect,
                radius: 5.0,
                fill: Some(vgrad(
                    cx,
                    rect.y,
                    rect.y + h,
                    vec![
                        (0.0, CAP_GRAY.lighten(0.24)),
                        (0.38, CAP_GRAY.darken(0.10)),
                        (0.5, CAP_GRAY.darken(0.30)),
                        (0.62, CAP_GRAY.darken(0.08)),
                        (1.0, CAP_GRAY.lighten(0.06)),
                    ],
                )),
                stroke: None,
            });
            ribs(rect, rect.y + 3.4, cy - h * 0.17, true, &mut inner);
            ribs(rect, cy + h * 0.20, rect.y + h - 2.6, true, &mut inner);
            // Surco central hundido con línea de índice clara.
            inner.push(Shape::Rect {
                rect: Rect::new(rect.x + 2.5, cy - h * 0.13, w - 5.0, h * 0.26),
                radius: 3.0,
                fill: Some(vgrad(
                    cx,
                    cy - h * 0.13,
                    cy + h * 0.13,
                    vec![
                        (0.0, CAP_GRAY.darken(0.46)),
                        (0.8, CAP_GRAY.darken(0.30)),
                        (1.0, CAP_GRAY.lighten(0.22)),
                    ],
                )),
                stroke: None,
            });
            inner.push(Shape::Line {
                from: Point::new(rect.x + 3.5, cy),
                to: Point::new(rect.x + w - 3.5, cy),
                stroke: Stroke::new(Color::rgb(246, 243, 236), 1.8),
            });
        }
        Some(color) => {
            // Cuerpo negro mate y franja de color desaturada, no caramelo.
            inner.push(Shape::Rect {
                rect,
                radius: 6.0,
                fill: Some(vgrad(
                    cx,
                    rect.y,
                    rect.y + h,
                    vec![
                        (0.0, BLACK.lighten(0.22)),
                        (0.5, BLACK),
                        (1.0, BLACK.darken(0.34)),
                    ],
                )),
                stroke: None,
            });
            ribs(rect, rect.y + 3.2, cy - h * 0.26, false, &mut inner);
            ribs(rect, cy + h * 0.29, rect.y + h - 2.4, false, &mut inner);
            let matte = color.mix(Color::rgb(128, 126, 124), 0.36).darken(0.05);
            let band = Rect::new(rect.x + 4.5, cy - h * 0.21, w - 9.0, h * 0.42);
            inner.push(Shape::Rect {
                rect: band,
                radius: 3.5,
                fill: Some(vgrad(
                    cx,
                    band.y,
                    band.y + band.h,
                    vec![
                        (0.0, matte.lighten(0.18)),
                        (0.55, matte),
                        (1.0, matte.darken(0.24)),
                    ],
                )),
                stroke: Some(Stroke::new(matte.darken(0.5), 0.8)),
            });
            inner.push(Shape::Line {
                from: Point::new(rect.x + 3.5, cy),
                to: Point::new(rect.x + w - 3.5, cy),
                stroke: Stroke::new(Color::rgb(246, 243, 236), 1.8),
            });
        }
    }
    // Luz lateral según el tema: velo en el flanco que mira a la luz.
    let (lx, _) = theme.light.direction();
    let fx = if lx < 0.0 { rect.x } else { rect.x + w - 7.0 };
    inner.push(Shape::Rect {
        rect: Rect::new(fx, rect.y, 7.0, h),
        radius: 5.0,
        fill: Some(Paint::Linear {
            from: Point::new(fx + if lx < 0.0 { 0.0 } else { 7.0 }, cy),
            to: Point::new(fx + if lx < 0.0 { 7.0 } else { 0.0 }, cy),
            stops: vec![
                Stop::new(0.0, Color::rgba(255, 255, 255, 34)),
                Stop::new(1.0, Color::rgba(255, 255, 255, 0)),
            ],
        }),
        stroke: None,
    });
    out.push(Shape::Clip {
        rect,
        radius: 5.5,
        shapes: inner,
    });
    out.push(Shape::Rect {
        rect,
        radius: 5.5,
        fill: None,
        stroke: Some(Stroke::new(Color::rgba(0, 0, 0, 150), 1.1)),
    });
    // Filo superior claro y canto inferior oscuro.
    for (dy, color, wdt) in [
        (1.6, Color::rgba(255, 255, 255, 74), 1.2),
        (h - 1.4, Color::rgba(0, 0, 0, 96), 1.3),
    ] {
        out.push(Shape::Line {
            from: Point::new(rect.x + 5.0, rect.y + dy),
            to: Point::new(rect.x + w - 5.0, rect.y + dy),
            stroke: Stroke::new(color, wdt),
        });
    }
}
