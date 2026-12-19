//! LCD retroiluminado, medidor LED de barra y fila de pasos.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

pub use crate::draw_steps::{draw_step_row, step_rect};

#[must_use]
pub fn draw_lcd(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let bezel = Rect::new(cell.x + 8.0, cell.y + 14.0, cell.w - 16.0, 58.0);
    let screen = bezel.inset(7.0);
    let mut out = vec![contact_shadow(theme, bezel.center(), bezel.w / 2.0, 34.0)];
    out.push(Shape::Rect {
        rect: bezel,
        radius: 9.0,
        fill: Some(Paint::lit(
            bezel.center(),
            bezel.w / 2.0,
            theme.light.direction(),
            Color::rgb(52, 50, 48),
            Color::rgb(12, 12, 12),
        )),
        stroke: Some(Stroke::new(Color::rgb(6, 6, 6), 1.4)),
    });
    // Canto del bisel: sombra arriba (hundido), luz abajo.
    for (dy, c, w) in [
        (2.0, Color::rgba(0, 0, 0, 160), 2.2),
        (bezel.h - 1.6, Color::rgba(255, 255, 255, 70), 1.4),
    ] {
        out.push(Shape::Line {
            from: Point::new(bezel.x + 8.0, bezel.y + dy),
            to: Point::new(bezel.x + bezel.w - 8.0, bezel.y + dy),
            stroke: Stroke::new(c, w),
        });
    }
    // Pantalla ámbar retroiluminada con viñeta y cristal.
    let amber = Color::rgb(255, 178, 72);
    out.push(Shape::Rect {
        rect: screen,
        radius: 5.0,
        fill: Some(Paint::Radial {
            center: screen.center(),
            radius: screen.w * 0.62,
            stops: vec![
                Stop::new(0.0, Color::rgb(92, 58, 16)),
                Stop::new(0.7, Color::rgb(58, 36, 10)),
                Stop::new(1.0, Color::rgb(34, 20, 5)),
            ],
        }),
        stroke: Some(Stroke::new(Color::rgb(0, 0, 0), 1.0)),
    });
    // Scanlines y rejilla de píxeles tenues + sombra interior superior.
    let mut scan = Vec::new();
    let mut sy = screen.y + 2.0;
    while sy < screen.y + screen.h - 1.0 {
        scan.push(Shape::Line {
            from: Point::new(screen.x + 2.0, sy),
            to: Point::new(screen.x + screen.w - 2.0, sy),
            stroke: Stroke::new(Color::rgba(20, 8, 0, 44), 1.0),
        });
        sy += 3.0;
    }
    let mut sx = screen.x + 3.0;
    while sx < screen.x + screen.w - 2.0 {
        scan.push(Shape::Line {
            from: Point::new(sx, screen.y + 2.0),
            to: Point::new(sx, screen.y + screen.h - 2.0),
            stroke: Stroke::new(Color::rgba(20, 8, 0, 16), 1.0),
        });
        sx += 4.0;
    }
    scan.push(Shape::Rect {
        rect: Rect::new(screen.x, screen.y, screen.w, 7.0),
        radius: 4.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 90))),
        stroke: None,
    });
    out.push(Shape::Clip {
        rect: screen,
        radius: 5.0,
        shapes: scan,
    });
    let text = if comp.text.is_empty() {
        "SINTER KIT"
    } else {
        &comp.text
    };
    // Glow del texto: copia difusa bajo la nítida.
    for (alpha, size) in [(38u8, 23.6f32), (255, 23.0)] {
        out.push(Shape::Text {
            pos: Point::new(screen.center().x, screen.center().y + 8.0),
            content: text.into(),
            size,
            color: amber.with_alpha(alpha),
            anchor: Anchor::Middle,
            bold: true,
            letter_spacing: 2.5,
        });
    }
    // Reflejo de cristal diagonal.
    out.push(Shape::Clip {
        rect: screen,
        radius: 5.0,
        shapes: vec![Shape::Path {
            cmds: vec![
                crate::display::PathCmd::Move(Point::new(screen.x, screen.y + screen.h * 0.55)),
                crate::display::PathCmd::Line(Point::new(screen.x + screen.w * 0.30, screen.y)),
                crate::display::PathCmd::Line(Point::new(screen.x + screen.w * 0.42, screen.y)),
                crate::display::PathCmd::Line(Point::new(
                    screen.x + screen.w * 0.12,
                    screen.y + screen.h * 0.55,
                )),
                crate::display::PathCmd::Close,
            ],
            fill: Some(Paint::solid(Color::rgba(255, 240, 210, 13))),
            stroke: None,
        }],
    });
    out.push(label(theme, cell, &comp.label));
    out
}

#[must_use]
pub fn draw_led_meter(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let cx = cell.center().x;
    let top = cell.y + 16.0;
    let segs = 14usize;
    let seg_h = 9.0;
    let gap = 2.6;
    let mut out = vec![contact_shadow(
        theme,
        Point::new(cx, top + 80.0),
        30.0,
        86.0,
    )];
    // Carril oscuro del medidor.
    out.push(Shape::Rect {
        rect: Rect::new(
            cx - 24.0,
            top - 6.0,
            48.0,
            segs as f32 * (seg_h + gap) + 8.0,
        ),
        radius: 8.0,
        fill: Some(Paint::Linear {
            from: Point::new(cx, top - 6.0),
            to: Point::new(cx, top + 170.0),
            stops: vec![
                Stop::new(0.0, Color::rgb(6, 6, 6)),
                Stop::new(0.12, Color::rgb(16, 16, 15)),
                Stop::new(1.0, Color::rgb(20, 19, 18)),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
    let peak_seg = (comp.aux.clamp(0.0, 1.0) * segs as f32).ceil() as i32 - 1;
    for i in 0..segs {
        // i=0 abajo (verde) .. arriba (rojo).
        let frac = (i + 1) as f32 / segs as f32;
        let color = if frac > 0.86 {
            Color::rgb(214, 62, 48)
        } else if frac > 0.68 {
            Color::rgb(228, 158, 52)
        } else {
            Color::rgb(74, 186, 96)
        };
        let lit = comp.value.clamp(0.0, 1.0) >= frac - 0.5 / segs as f32;
        let is_peak = i as i32 == peak_seg && comp.aux > comp.value;
        let y = top + (segs - 1 - i) as f32 * (seg_h + gap);
        let seg = Rect::new(cx - 17.0, y, 34.0, seg_h);
        let fill = if lit || is_peak {
            Paint::Linear {
                from: Point::new(seg.x, seg.y),
                to: Point::new(seg.x, seg.y + seg.h),
                stops: vec![
                    Stop::new(0.0, color.lighten(0.28)),
                    Stop::new(0.45, color),
                    Stop::new(1.0, color.darken(0.28)),
                ],
            }
        } else {
            Paint::Linear {
                from: Point::new(seg.x, seg.y),
                to: Point::new(seg.x, seg.y + seg.h),
                stops: vec![
                    Stop::new(0.0, color.darken(0.68)),
                    Stop::new(1.0, color.darken(0.84)),
                ],
            }
        };
        if lit {
            out.push(Shape::Rect {
                rect: seg.inset(-1.6),
                radius: 3.5,
                fill: Some(Paint::solid(color.with_alpha(26))),
                stroke: None,
            });
        }
        out.push(Shape::Rect {
            rect: seg,
            radius: 2.5,
            fill: Some(fill),
            stroke: Some(Stroke::new(color.darken(0.75), 0.8)),
        });
        out.push(Shape::Line {
            from: Point::new(seg.x + 2.5, seg.y + 1.1),
            to: Point::new(seg.x + seg.w - 2.5, seg.y + 1.1),
            stroke: Stroke::new(
                Color::rgba(255, 255, 255, if lit || is_peak { 110 } else { 34 }),
                1.0,
            ),
        });
    }
    // Escala dB a la derecha.
    for (frac, txt) in [(1.0, "0"), (0.72, "-6"), (0.44, "-12"), (0.16, "-24")] {
        let y = top + (1.0 - frac) * segs as f32 * (seg_h + gap) + 4.0;
        out.push(Shape::Line {
            from: Point::new(cx + 24.0, y - 3.0),
            to: Point::new(cx + 28.5, y - 3.0),
            stroke: Stroke::new(theme.label_dim.with_alpha(180), 1.0),
        });
        out.push(Shape::Text {
            pos: Point::new(cx + 31.0, y),
            content: txt.into(),
            size: 9.5,
            color: theme.label,
            anchor: Anchor::Start,
            bold: false,
            letter_spacing: 0.0,
        });
    }
    out.push(label(theme, cell, &comp.label));
    out
}

/// Display LED de dígitos: bisel negro hundido, pantalla rojo oscuro
/// con dígitos fantasma 8.8.8 y texto encendido con glow contenido.
#[must_use]
pub fn draw_led_display(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let bezel = Rect::new(cell.x + 8.0, cell.y + 14.0, cell.w - 16.0, 58.0);
    let screen = bezel.inset(6.0);
    let led = theme.led_display;
    let mut out = vec![contact_shadow(theme, bezel.center(), bezel.w / 2.0, 34.0)];
    out.push(Shape::Rect {
        rect: bezel,
        radius: 7.0,
        fill: Some(Paint::lit(
            bezel.center(),
            bezel.w / 2.0,
            theme.light.direction(),
            Color::rgb(40, 40, 44),
            Color::rgb(10, 10, 12),
        )),
        stroke: Some(Stroke::new(Color::rgb(4, 4, 5), 1.4)),
    });
    out.push(Shape::Rect {
        rect: screen,
        radius: 4.0,
        fill: Some(Paint::Radial {
            center: screen.center(),
            radius: screen.w * 0.62,
            stops: vec![
                Stop::new(0.0, led.darken(0.78)),
                Stop::new(0.7, led.darken(0.88)),
                Stop::new(1.0, Color::rgb(16, 3, 3)),
            ],
        }),
        stroke: Some(Stroke::new(Color::rgb(0, 0, 0), 1.0)),
    });
    let text = if comp.text.is_empty() {
        "P.01"
    } else {
        &comp.text
    };
    // Segmentos apagados de fondo y dígitos encendidos con halo.
    for (content, alpha, size) in [
        ("8.8.8", 36u8, 30.0f32),
        (text, 70, 30.6),
        (text, 255, 30.0),
    ] {
        out.push(Shape::Text {
            pos: Point::new(screen.center().x, screen.center().y + 11.0),
            content: content.into(),
            size,
            color: led.with_alpha(alpha),
            anchor: Anchor::Middle,
            bold: true,
            letter_spacing: 3.0,
        });
    }
    out.push(label(theme, cell, &comp.label));
    out
}
