//! Teclado de piano y ruedas pitch/mod.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

/// Nota (0..=23) bajo un punto del piano; compartido con el gesto.
#[must_use]
pub fn piano_note_at(cell: Rect, x: f32, y: f32) -> Option<usize> {
    let area = piano_rect(cell);
    if x < area.x || x > area.x + area.w || y < area.y || y > area.y + area.h {
        return None;
    }
    let white_w = area.w / 14.0;
    // Negras primero: están encima en la mitad superior.
    if y < area.y + area.h * 0.62 {
        for (wi, semi) in [
            (0, 1),
            (1, 3),
            (3, 6),
            (4, 8),
            (5, 10),
            (7, 13),
            (8, 15),
            (10, 18),
            (11, 20),
            (12, 22),
        ] {
            let bx = area.x + (wi + 1) as f32 * white_w;
            if (x - bx).abs() < white_w * 0.30 {
                return Some(semi);
            }
        }
    }
    let wi = ((x - area.x) / white_w).floor() as usize;
    let semis = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23];
    semis.get(wi.min(13)).copied()
}

#[must_use]
pub fn piano_rect(cell: Rect) -> Rect {
    Rect::new(cell.x + 10.0, cell.y + 14.0, cell.w - 20.0, 102.0)
}

#[must_use]
pub fn draw_piano(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let area = piano_rect(cell);
    let pressed = (comp.value.clamp(0.0, 1.0) * 23.0).round() as usize;
    let mut out = vec![contact_shadow(theme, area.center(), area.w / 2.0, 56.0)];
    out.push(Shape::Rect {
        rect: area.inset(-6.0),
        radius: 10.0,
        fill: Some(Paint::solid(Color::rgb(12, 11, 11))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
    let white_w = area.w / 14.0;
    let semis = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23];
    for (i, semi) in semis.iter().enumerate() {
        let key = Rect::new(
            area.x + i as f32 * white_w + 0.7,
            area.y,
            white_w - 1.4,
            area.h,
        );
        let down = *semi == pressed && comp.aux > 0.5;
        let ivory = Color::rgb(247, 244, 237);
        let face = if down {
            ivory.mix(theme.accent, 0.30)
        } else {
            ivory
        };
        let ky = key.y + if down { 2.5 } else { 0.0 };
        let kh = key.h - if down { 2.5 } else { 0.0 };
        out.push(Shape::Rect {
            rect: Rect::new(key.x, ky, key.w, kh),
            radius: 3.0,
            fill: Some(Paint::Linear {
                from: Point::new(key.x, ky),
                to: Point::new(key.x, ky + kh),
                stops: vec![
                    Stop::new(0.0, face.darken(if down { 0.20 } else { 0.13 })),
                    Stop::new(0.18, face.darken(0.03)),
                    Stop::new(0.86, face),
                    Stop::new(1.0, face.darken(0.10)),
                ],
            }),
            stroke: Some(Stroke::new(Color::rgb(118, 112, 102), 0.9)),
        });
        // Cara frontal (labio) + sombra entre teclas + luz del canto.
        out.push(Shape::Rect {
            rect: Rect::new(key.x + 0.8, ky + kh - 11.0, key.w - 1.6, 10.2),
            radius: 2.5,
            stroke: None,
            fill: Some(Paint::Linear {
                from: Point::new(key.x, ky + kh - 11.0),
                to: Point::new(key.x, ky + kh),
                stops: vec![
                    Stop::new(0.0, face.darken(0.16)),
                    Stop::new(1.0, face.darken(0.30)),
                ],
            }),
        });
        out.push(Shape::Line {
            from: Point::new(key.x + 2.0, ky + kh - 11.5),
            to: Point::new(key.x + key.w - 2.0, ky + kh - 11.5),
            stroke: Stroke::new(Color::rgba(255, 255, 255, 130), 1.2),
        });
        out.push(Shape::Line {
            from: Point::new(key.x + key.w - 1.4, ky + 4.0),
            to: Point::new(key.x + key.w - 1.4, ky + kh - 12.0),
            stroke: Stroke::new(Color::rgba(60, 52, 40, 70), 1.6),
        });
    }
    for (wi, semi) in [
        (0, 1),
        (1, 3),
        (3, 6),
        (4, 8),
        (5, 10),
        (7, 13),
        (8, 15),
        (10, 18),
        (11, 20),
        (12, 22),
    ] {
        let bx = area.x + (wi + 1) as f32 * white_w;
        let key = Rect::new(bx - white_w * 0.30, area.y, white_w * 0.60, area.h * 0.62);
        let down = semi == pressed && comp.aux > 0.5;
        let ebony = Color::rgb(26, 25, 25);
        let ky = key.y + if down { 2.5 } else { 0.0 };
        let kh = key.h - if down { 1.5 } else { 0.0 };
        // Sombra arrojada sobre las blancas.
        out.push(Shape::Rect {
            rect: Rect::new(key.x + 3.0, ky + 3.0, key.w, kh),
            radius: 3.0,
            stroke: None,
            fill: Some(Paint::solid(Color::rgba(30, 24, 16, 72))),
        });
        // Cuerpo/frontal de la negra.
        out.push(Shape::Rect {
            rect: Rect::new(key.x, ky, key.w, kh),
            radius: 3.0,
            fill: Some(Paint::Linear {
                from: Point::new(key.x, ky),
                to: Point::new(key.x, ky + kh),
                stops: vec![
                    Stop::new(0.0, ebony.lighten(0.16)),
                    Stop::new(0.78, ebony),
                    Stop::new(1.0, ebony.lighten(if down { 0.30 } else { 0.20 })),
                ],
            }),
            stroke: Some(Stroke::new(Color::rgb(0, 0, 0), 1.0)),
        });
        // Cara superior biselada, con tinte del tema si está presionada.
        let top = if down {
            ebony.mix(theme.accent, 0.35)
        } else {
            ebony
        };
        out.push(Shape::Rect {
            rect: Rect::new(key.x + 2.6, ky + 2.0, key.w - 5.2, kh * 0.76),
            radius: 2.5,
            stroke: Some(Stroke::new(Color::rgba(0, 0, 0, 160), 0.8)),
            fill: Some(Paint::lit(
                key.center(),
                key.w,
                theme.light.direction(),
                top.lighten(0.46),
                top.darken(0.35),
            )),
        });
        out.push(Shape::Line {
            from: Point::new(key.x + 4.0, ky + kh - 4.0),
            to: Point::new(key.x + key.w - 4.0, ky + kh - 4.0),
            stroke: Stroke::new(Color::rgba(255, 255, 255, 72), 1.6),
        });
    }
    out.push(label(theme, cell, &comp.label));
    out
}

#[must_use]
pub fn draw_wheel(theme: &Theme, cell: Rect, comp: &Component, pitch: bool) -> Vec<Shape> {
    let slot = Rect::new(cell.center().x - 17.0, cell.y + 14.0, 34.0, 148.0);
    let mut out = vec![contact_shadow(theme, slot.center(), 24.0, 78.0)];
    out.push(Shape::Rect {
        rect: slot,
        radius: 15.0,
        fill: Some(Paint::Linear {
            from: Point::new(slot.x, slot.y),
            to: Point::new(slot.x + slot.w, slot.y),
            stops: vec![
                Stop::new(0.0, Color::rgb(4, 4, 4)),
                Stop::new(0.5, Color::rgb(13, 12, 12)),
                Stop::new(1.0, Color::rgb(5, 5, 5)),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
    // Rueda: disco vertical recortado por la ranura, estrías que se mueven.
    let cy = slot.center().y;
    let offset = (comp.value.clamp(0.0, 1.0) - 0.5) * 46.0;
    let mut wheel = Vec::new();
    let rubber = Color::rgb(36, 35, 34);
    wheel.push(Shape::Ellipse {
        center: Point::new(slot.center().x, cy),
        rx: 12.5,
        ry: 86.0,
        fill: Some(Paint::lit(
            slot.center(),
            40.0,
            theme.light.direction(),
            rubber.lighten(0.30),
            rubber.darken(0.55),
        )),
        stroke: Some(Stroke::new(Color::rgb(0, 0, 0), 1.0)),
    });
    // Moleteado fino: estrías cortas, atenuadas hacia los extremos curvos.
    for i in -16..=16 {
        let y = cy + i as f32 * 6.0 - offset;
        if y > slot.y + 5.0 && y < slot.y + slot.h - 5.0 {
            let fade = 1.0 - ((y - cy) / (slot.h / 2.0)).abs().powi(2);
            wheel.push(Shape::Line {
                from: Point::new(slot.x + 6.5, y),
                to: Point::new(slot.x + slot.w - 6.5, y),
                stroke: Stroke::new(Color::rgba(0, 0, 0, (80.0 * fade) as u8), 1.3),
            });
            wheel.push(Shape::Line {
                from: Point::new(slot.x + 6.5, y + 1.4),
                to: Point::new(slot.x + slot.w - 6.5, y + 1.4),
                stroke: Stroke::new(Color::rgba(255, 255, 255, (40.0 * fade) as u8), 0.9),
            });
        }
    }
    // Columna de luz y sombras laterales de la curvatura.
    for (dx, c, w) in [
        (-5.0, Color::rgba(255, 255, 255, 34), 5.0),
        (-11.0, Color::rgba(0, 0, 0, 120), 4.0),
        (11.0, Color::rgba(0, 0, 0, 140), 4.0),
    ] {
        wheel.push(Shape::Line {
            from: Point::new(slot.center().x + dx, slot.y + 8.0),
            to: Point::new(slot.center().x + dx, slot.y + slot.h - 8.0),
            stroke: Stroke::new(c, w),
        });
    }
    // Marca central (pitch) o de valor (mod).
    let mark_y = if pitch {
        cy - offset
    } else {
        slot.y + slot.h - comp.value * slot.h
    };
    for (c, w) in [(Color::rgba(0, 0, 0, 170), 4.6), (theme.accent, 2.4)] {
        wheel.push(Shape::Line {
            from: Point::new(slot.x + 6.0, mark_y),
            to: Point::new(slot.x + slot.w - 6.0, mark_y),
            stroke: Stroke::new(c, w),
        });
    }
    out.push(Shape::Clip {
        rect: slot,
        radius: 15.0,
        shapes: wheel,
    });
    // Canto de la ranura: luz en el borde inferior, sombra en el superior.
    out.push(Shape::Rect {
        rect: slot,
        radius: 15.0,
        fill: None,
        stroke: Some(Stroke::new(Color::rgba(255, 255, 255, 36), 1.2)),
    });
    if pitch {
        for (a, b) in [
            (slot.x - 7.0, slot.x - 2.0),
            (slot.x + slot.w + 2.0, slot.x + slot.w + 7.0),
        ] {
            out.push(Shape::Line {
                from: Point::new(a, cy),
                to: Point::new(b, cy),
                stroke: Stroke::new(theme.tick, 2.0),
            });
        }
    }
    out.push(label(theme, cell, &comp.label));
    out
}
