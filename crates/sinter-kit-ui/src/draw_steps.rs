//! Tecla de paso rectangular tipo secuenciador clásico.
use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_switches::led_shapes;
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

/// Geometría de la fila de pasos, compartida con el hit-test.
#[must_use]
pub fn step_rect(cell: Rect, i: usize) -> Rect {
    let inner = Rect::new(cell.x + 10.0, cell.y + 18.0, cell.w - 20.0, 44.0);
    let w = inner.w / 16.0;
    Rect::new(inner.x + i as f32 * w + 2.0, inner.y, w - 4.0, inner.h)
}

#[must_use]
pub fn draw_step_row(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut out = Vec::new();
    let playhead = (comp.aux.clamp(0.0, 0.999) * 16.0) as usize;
    for i in 0..16usize {
        let r = step_rect(cell, i);
        let active = comp.steps & (1 << i) != 0;
        let beat = i % 4 == 0;
        // Estados de la referencia: inactivo crema, seleccionado
        // naranja, paso activo (playhead sobre paso) rojo.
        let base = if active && i == playhead {
            Color::rgb(214, 44, 34)
        } else if active {
            Color::rgb(238, 128, 28)
        } else if beat {
            Color::rgb(232, 224, 204)
        } else {
            Color::rgb(214, 205, 184)
        };
        out.push(contact_shadow(theme, r.center(), r.w / 2.0, 24.0));
        // Pared lateral inferior: la tecla tiene canto, no es papel.
        out.push(Shape::Rect {
            rect: Rect::new(r.x, r.y + 3.5, r.w, r.h),
            radius: 6.0,
            fill: Some(Paint::Solid(base.darken(0.52))),
            stroke: None,
        });
        out.push(Shape::Rect {
            rect: r,
            radius: 6.0,
            fill: Some(Paint::lit(
                r.center(),
                r.w,
                theme.light.direction(),
                base.lighten(0.28),
                base.darken(0.42),
            )),
            stroke: Some(Stroke::new(
                if i == playhead {
                    theme.accent
                } else {
                    base.darken(0.55)
                },
                if i == playhead { 2.2 } else { 1.1 },
            )),
        });
        // Hueco interior de la tecla rectangular.
        out.push(Shape::Rect {
            rect: Rect::new(r.x + 4.0, r.y + 20.0, r.w - 8.0, r.h - 27.0),
            radius: 4.0,
            fill: Some(Paint::lit(
                r.center(),
                r.w,
                theme.light.direction(),
                base.darken(0.10),
                base.darken(0.34),
            )),
            stroke: Some(Stroke::new(base.darken(0.45), 0.9)),
        });
        out.push(Shape::Line {
            from: Point::new(r.x + 5.0, r.y + 1.8),
            to: Point::new(r.x + r.w - 5.0, r.y + 1.8),
            stroke: Stroke::new(Color::rgba(255, 255, 255, 120), 1.3),
        });
        // LED del paso: encendido si activo, destello en playhead.
        let level = if active {
            if i == playhead {
                1.0
            } else {
                0.75
            }
        } else if i == playhead {
            0.35
        } else {
            0.0
        };
        out.extend(led_shapes(
            theme,
            Point::new(r.center().x, r.y + 12.0),
            4.2,
            Color::rgb(255, 64, 48),
            level,
        ));
        out.push(Shape::Text {
            pos: Point::new(r.center().x, r.y + r.h - 7.0),
            content: format!("{}", i + 1),
            size: 10.5,
            color: if active {
                Color::rgba(255, 255, 255, 235)
            } else {
                Color::rgb(74, 68, 56)
            },
            anchor: Anchor::Middle,
            bold: beat,
            letter_spacing: 0.0,
        });
    }
    out.push(label(theme, cell, &comp.label));
    out
}
