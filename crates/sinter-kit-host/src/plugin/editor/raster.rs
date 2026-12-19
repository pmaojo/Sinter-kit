//! Raster software de la display list del SDK sobre tiny-skia.
//!
//! Es el renderer del editor de plugin: la misma display list que
//! pintan wgpu (standalone), Canvas2D (web/Android) y SVG, sin GPU.
//! Las texturas procedurales se aproximan con patrón de píxeles
//! (como en Android); gradientes, clip, sombra y texto de trazos
//! van completos. Sin caché por capa: se repinta solo cuando el
//! panel cambia (dirty) o llega automatización, no por frame.

use super::paint::{paint, ts_color};
use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Anchor, DisplayList, Paint as UiPaint, PathCmd, Shape};
use sinter_kit_ui::font;
use tiny_skia::{FillRule, Mask, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

/// Escala y desplazamiento para encajar el panel en la ventana
/// (letterbox centrado). La carcasa usa lo mismo para el puntero.
#[must_use]
pub fn fit(panel: (f32, f32), window: (u32, u32)) -> (f32, f32, f32) {
    let scale = (window.0 as f32 / panel.0.max(1.0))
        .min(window.1 as f32 / panel.1.max(1.0))
        .max(0.01);
    (
        scale,
        (window.0 as f32 - panel.0 * scale) / 2.0,
        (window.1 as f32 - panel.1 * scale) / 2.0,
    )
}

/// Pinta la display list en un pixmap del tamaño de la ventana.
#[must_use]
pub fn render(list: &DisplayList, width: u32, height: u32) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(width.max(1), height.max(1))?;
    pixmap.fill(tiny_skia::Color::from_rgba8(24, 24, 26, 255));
    let (scale, ox, oy) = fit((list.width, list.height), (width, height));
    let transform = Transform::from_scale(scale, scale).post_translate(ox, oy);
    for shape in &list.shapes {
        draw(&mut pixmap, shape, transform, None);
    }
    Some(pixmap)
}

fn path_from(cmds: &[PathCmd]) -> Option<Path> {
    let mut builder = PathBuilder::new();
    for cmd in cmds {
        match *cmd {
            PathCmd::Move(p) => builder.move_to(p.x, p.y),
            PathCmd::Line(p) => builder.line_to(p.x, p.y),
            PathCmd::Quad(c, p) => builder.quad_to(c.x, c.y, p.x, p.y),
            PathCmd::Cubic(c1, c2, p) => builder.cubic_to(c1.x, c1.y, c2.x, c2.y, p.x, p.y),
            PathCmd::Close => builder.close(),
        }
    }
    builder.finish()
}

fn rounded_rect(rect: sinter_kit_ui::display::Rect, radius: f32) -> Option<Path> {
    let r = radius.clamp(0.0, (rect.w.min(rect.h) / 2.0).max(0.0));
    let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.quad_to(x + w, y, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.quad_to(x + w, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.quad_to(x, y + h, x, y + h - r);
    b.line_to(x, y + r);
    b.quad_to(x, y, x + r, y);
    b.close();
    b.finish()
}

fn fill_stroke(
    pixmap: &mut Pixmap,
    path: &Path,
    fill: &Option<UiPaint>,
    stroke: &Option<sinter_kit_ui::display::Stroke>,
    transform: Transform,
    mask: Option<&Mask>,
) {
    if let Some(fill) = fill {
        pixmap.fill_path(path, &paint(fill), FillRule::Winding, transform, mask);
    }
    if let Some(stroke) = stroke {
        let mut p = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        p.set_color(ts_color(stroke.color));
        let ts_stroke = Stroke {
            width: stroke.width.max(0.1),
            ..Stroke::default()
        };
        pixmap.stroke_path(path, &p, &ts_stroke, transform, mask);
    }
}

fn draw(pixmap: &mut Pixmap, shape: &Shape, transform: Transform, mask: Option<&Mask>) {
    match shape {
        Shape::Path { cmds, fill, stroke } => {
            if let Some(path) = path_from(cmds) {
                fill_stroke(pixmap, &path, fill, stroke, transform, mask);
            }
        }
        Shape::Circle {
            center,
            radius,
            fill,
            stroke,
        } => {
            let mut b = PathBuilder::new();
            b.push_circle(center.x, center.y, *radius);
            if let Some(path) = b.finish() {
                fill_stroke(pixmap, &path, fill, stroke, transform, mask);
            }
        }
        Shape::Ellipse {
            center,
            rx,
            ry,
            fill,
            stroke,
        } => {
            if let Some(rect) =
                tiny_skia::Rect::from_xywh(center.x - rx, center.y - ry, rx * 2.0, ry * 2.0)
            {
                let mut b = PathBuilder::new();
                b.push_oval(rect);
                if let Some(path) = b.finish() {
                    fill_stroke(pixmap, &path, fill, stroke, transform, mask);
                }
            }
        }
        Shape::Rect {
            rect,
            radius,
            fill,
            stroke,
        } => {
            if let Some(path) = rounded_rect(*rect, *radius) {
                fill_stroke(pixmap, &path, fill, stroke, transform, mask);
            }
        }
        Shape::Line { from, to, stroke } => {
            let mut b = PathBuilder::new();
            b.move_to(from.x, from.y);
            b.line_to(to.x, to.y);
            if let Some(path) = b.finish() {
                fill_stroke(pixmap, &path, &None, &Some(*stroke), transform, mask);
            }
        }
        Shape::Text {
            pos,
            content,
            size,
            color,
            anchor,
            bold,
            letter_spacing,
        } => draw_text(
            pixmap,
            *pos,
            content,
            *size,
            *color,
            *anchor,
            *bold,
            *letter_spacing,
            transform,
            mask,
        ),
        Shape::Shadow {
            center,
            rx,
            ry,
            alpha,
        } => {
            // Elipse negra translúcida en pasos: difuminado barato.
            for (i, shrink) in [1.0f32, 0.82, 0.64].iter().enumerate() {
                let a = (alpha * 255.0 / (i as f32 + 1.0)).clamp(0.0, 255.0) as u8;
                if let Some(rect) = tiny_skia::Rect::from_xywh(
                    center.x - rx * shrink,
                    center.y - ry * shrink,
                    rx * 2.0 * shrink,
                    ry * 2.0 * shrink,
                ) {
                    let mut b = PathBuilder::new();
                    b.push_oval(rect);
                    if let Some(path) = b.finish() {
                        let fill = UiPaint::Solid(Color::rgba(0, 0, 0, a));
                        fill_stroke(pixmap, &path, &Some(fill), &None, transform, mask);
                    }
                }
            }
        }
        Shape::Clip {
            rect,
            radius,
            shapes,
        } => {
            let clip_mask = rounded_rect(*rect, *radius).and_then(|path| {
                let mut m = Mask::new(pixmap.width(), pixmap.height())?;
                m.fill_path(&path, FillRule::Winding, true, transform);
                Some(m)
            });
            for inner in shapes {
                draw(pixmap, inner, transform, clip_mask.as_ref().or(mask));
            }
        }
        Shape::Layer { shapes, .. } => {
            for inner in shapes {
                draw(pixmap, inner, transform, mask);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    pixmap: &mut Pixmap,
    pos: sinter_kit_ui::display::Point,
    content: &str,
    size: f32,
    color: Color,
    anchor: Anchor,
    bold: bool,
    letter_spacing: f32,
    transform: Transform,
    mask: Option<&Mask>,
) {
    let width = font::text_width(content, size, letter_spacing);
    let x = match anchor {
        Anchor::Start => pos.x,
        Anchor::Middle => pos.x - width / 2.0,
        Anchor::End => pos.x - width,
    };
    let mut p = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    p.set_color(ts_color(color));
    let stroke = Stroke {
        width: (size * if bold { 0.16 } else { 0.11 }).max(0.6),
        line_cap: tiny_skia::LineCap::Round,
        line_join: tiny_skia::LineJoin::Round,
        ..Stroke::default()
    };
    for line in font::text_polylines(content, x, pos.y, size, letter_spacing) {
        let mut b = PathBuilder::new();
        for (i, (px, py)) in line.iter().enumerate() {
            if i == 0 {
                b.move_to(*px, *py);
            } else {
                b.line_to(*px, *py);
            }
        }
        if let Some(path) = b.finish() {
            pixmap.stroke_path(&path, &p, &stroke, transform, mask);
        }
    }
}
