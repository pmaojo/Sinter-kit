//! Rasterizador de un subconjunto declarado de la display list: rects,
//! círculos, líneas, paths (Bézier aplanadas), texto 3x5, capas. Gradientes
//! por píxel; texturas a su color base; sombras con mezcla alfa.

use crate::font;
use crate::framebuffer::Framebuffer;
pub use crate::prims::{draw_circle, draw_line, draw_text};
use alloc::vec::Vec;
use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Anchor, DisplayList, Paint, PathCmd, Point, Shape, Texture};

/// Pinta la display list escalada para caber en el framebuffer.
pub fn render_display_list(fb: &mut Framebuffer, list: &DisplayList) {
    let sx = fb.width() as f32 / list.width.max(1.0);
    let sy = fb.height() as f32 / list.height.max(1.0);
    let s = sx.min(sy);
    let ox = (fb.width() as f32 - list.width * s) / 2.0;
    let oy = (fb.height() as f32 - list.height * s) / 2.0;
    for shape in &list.shapes {
        draw_shape(fb, shape, s, ox, oy);
    }
}

fn px(p: Point, s: f32, ox: f32, oy: f32) -> (i32, i32) {
    ((p.x * s + ox) as i32, (p.y * s + oy) as i32)
}

fn paint_at(paint: &Paint, x: i32, y: i32, s: f32, ox: f32, oy: f32) -> Color {
    match paint {
        Paint::Solid(c) => *c,
        Paint::Textured(t) => match t {
            Texture::Knurl { base, .. }
            | Texture::Ribbed { base, .. }
            | Texture::Brushed { base }
            | Texture::Paper { base } => *base,
        },
        Paint::Linear { from, to, stops } => {
            let (fx, fy) = ((x as f32 - ox) / s, (y as f32 - oy) / s);
            let (dx, dy) = (to.x - from.x, to.y - from.y);
            let len2 = dx * dx + dy * dy;
            let t = if len2 > 0.0 {
                (((fx - from.x) * dx + (fy - from.y) * dy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            sample_stops(stops, t)
        }
        Paint::Radial {
            center,
            radius,
            stops,
        } => {
            let (fx, fy) = ((x as f32 - ox) / s, (y as f32 - oy) / s);
            let d = ((fx - center.x).powi(2) + (fy - center.y).powi(2)).sqrt();
            sample_stops(stops, (d / radius.max(1.0)).clamp(0.0, 1.0))
        }
    }
}

fn sample_stops(stops: &[sinter_kit_ui::display::Stop], t: f32) -> Color {
    if stops.is_empty() {
        return Color::rgb(0, 0, 0);
    }
    for w in stops.windows(2) {
        if t <= w[1].at {
            let span = (w[1].at - w[0].at).max(f32::EPSILON);
            return w[0].color.mix(w[1].color, (t - w[0].at) / span);
        }
    }
    stops[stops.len() - 1].color
}

fn flatten(cmds: &[PathCmd]) -> Vec<Vec<Point>> {
    let mut polys: Vec<Vec<Point>> = Vec::new();
    let mut cur: Vec<Point> = Vec::new();
    let mut pos = Point::new(0.0, 0.0);
    for cmd in cmds {
        match *cmd {
            PathCmd::Move(p) => {
                if cur.len() > 1 {
                    polys.push(core::mem::take(&mut cur));
                }
                cur.push(p);
                pos = p;
            }
            PathCmd::Line(p) => {
                cur.push(p);
                pos = p;
            }
            PathCmd::Quad(c, p) => {
                for i in 1..=8 {
                    let t = i as f32 / 8.0;
                    let u = 1.0 - t;
                    cur.push(Point::new(
                        u * u * pos.x + 2.0 * u * t * c.x + t * t * p.x,
                        u * u * pos.y + 2.0 * u * t * c.y + t * t * p.y,
                    ));
                }
                pos = p;
            }
            PathCmd::Cubic(c1, c2, p) => {
                for i in 1..=12 {
                    let t = i as f32 / 12.0;
                    let u = 1.0 - t;
                    cur.push(Point::new(
                        u * u * u * pos.x
                            + 3.0 * u * u * t * c1.x
                            + 3.0 * u * t * t * c2.x
                            + t * t * t * p.x,
                        u * u * u * pos.y
                            + 3.0 * u * u * t * c1.y
                            + 3.0 * u * t * t * c2.y
                            + t * t * t * p.y,
                    ));
                }
                pos = p;
            }
            PathCmd::Close => {
                if cur.len() > 1 {
                    polys.push(core::mem::take(&mut cur));
                }
            }
        }
    }
    if cur.len() > 1 {
        polys.push(cur);
    }
    polys
}

fn fill_poly(fb: &mut Framebuffer, poly: &[Point], paint: &Paint, s: f32, ox: f32, oy: f32) {
    let pts: Vec<(f32, f32)> = poly.iter().map(|p| (p.x * s + ox, p.y * s + oy)).collect();
    let min_y = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min) as i32;
    let max_y = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max) as i32;
    for y in min_y..=max_y {
        let mut nodes: Vec<f32> = Vec::new();
        for i in 0..pts.len() {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % pts.len()];
            if (y0 <= y as f32 && y1 > y as f32) || (y1 <= y as f32 && y0 > y as f32) {
                nodes.push(x0 + (y as f32 - y0) / (y1 - y0) * (x1 - x0));
            }
        }
        nodes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
        for pair in nodes.as_chunks::<2>().0 {
            for x in pair[0] as i32..=pair[1] as i32 {
                let c = paint_at(paint, x, y, s, ox, oy);
                fb.set_pixel(x, y, c);
            }
        }
    }
}

fn draw_shape(fb: &mut Framebuffer, shape: &Shape, s: f32, ox: f32, oy: f32) {
    match shape {
        Shape::Rect {
            rect, fill, stroke, ..
        } => {
            let (x, y) = px(Point::new(rect.x, rect.y), s, ox, oy);
            let (w, h) = ((rect.w * s) as i32, (rect.h * s) as i32);
            if let Some(p) = fill {
                for yy in y..y + h {
                    for xx in x..x + w {
                        let c = paint_at(p, xx, yy, s, ox, oy);
                        fb.set_pixel(xx, yy, c);
                    }
                }
            }
            if let Some(st) = stroke {
                let lw = (st.width * s).max(1.0) as i32;
                draw_line(fb, x, y, x + w, y, lw, st.color);
                draw_line(fb, x, y + h, x + w, y + h, lw, st.color);
                draw_line(fb, x, y, x, y + h, lw, st.color);
                draw_line(fb, x + w, y, x + w, y + h, lw, st.color);
            }
        }
        Shape::Circle {
            center,
            radius,
            fill,
            stroke,
        } => {
            let (cx, cy) = px(*center, s, ox, oy);
            let r = (radius * s) as i32;
            let fc = fill.as_ref().map(|p| paint_at(p, cx, cy, s, ox, oy));
            draw_circle(fb, cx, cy, r, fc, stroke.map(|st| st.color));
        }
        Shape::Ellipse {
            center,
            rx,
            ry,
            fill,
            stroke,
        } => {
            let (cx, cy) = px(*center, s, ox, oy);
            let (rx, ry) = ((rx * s) as i32, (ry * s) as i32);
            for y in cy - ry..=cy + ry {
                for x in cx - rx..=cx + rx {
                    let d = ((x - cx) as f32 / rx.max(1) as f32).powi(2)
                        + ((y - cy) as f32 / ry.max(1) as f32).powi(2);
                    if d <= 1.0 {
                        if d > 0.85 {
                            if let Some(c) = stroke.map(|st| st.color) {
                                fb.set_pixel(x, y, c);
                                continue;
                            }
                        }
                        if let Some(p) = fill {
                            let c = paint_at(p, x, y, s, ox, oy);
                            fb.set_pixel(x, y, c);
                        }
                    }
                }
            }
        }
        Shape::Line { from, to, stroke } => {
            let (x0, y0) = px(*from, s, ox, oy);
            let (x1, y1) = px(*to, s, ox, oy);
            draw_line(
                fb,
                x0,
                y0,
                x1,
                y1,
                (stroke.width * s).max(1.0) as i32,
                stroke.color,
            );
        }
        Shape::Path { cmds, fill, stroke } => {
            for poly in flatten(cmds) {
                if let Some(p) = fill {
                    fill_poly(fb, &poly, p, s, ox, oy);
                }
                if let Some(st) = stroke {
                    for w in poly.windows(2) {
                        let (x0, y0) = px(w[0], s, ox, oy);
                        let (x1, y1) = px(w[1], s, ox, oy);
                        draw_line(fb, x0, y0, x1, y1, (st.width * s).max(1.0) as i32, st.color);
                    }
                }
            }
        }
        Shape::Text {
            pos,
            content,
            size,
            color,
            anchor,
            ..
        } => {
            let scale = ((size * s) / 5.0).round().max(1.0) as u32;
            let w = font::text_width(content, scale) as i32;
            let (mut x, y) = px(*pos, s, ox, oy);
            match anchor {
                Anchor::Middle => x -= w / 2,
                Anchor::End => x -= w,
                Anchor::Start => {}
            }
            draw_text(fb, x, y - (5 * scale as i32) / 2, content, scale, *color);
        }
        Shape::Shadow {
            center,
            rx,
            ry,
            alpha,
        } => {
            let (cx, cy) = px(*center, s, ox, oy);
            let (rx, ry) = ((rx * s) as i32, (ry * s) as i32);
            for y in cy - ry..=cy + ry {
                for x in cx - rx..=cx + rx {
                    let d = ((x - cx) as f32 / rx.max(1) as f32).powi(2)
                        + ((y - cy) as f32 / ry.max(1) as f32).powi(2);
                    if d <= 1.0 {
                        let a = (alpha * (1.0 - d) * 255.0) as u8;
                        blend_pixel(fb, x, y, Color::rgba(0, 0, 0, a));
                    }
                }
            }
        }
        Shape::Clip { shapes, .. } | Shape::Layer { shapes, .. } => {
            // Sin recorte redondeado en LCD: se pinta el contenido.
            for inner in shapes {
                draw_shape(fb, inner, s, ox, oy);
            }
        }
    }
}

fn blend_pixel(fb: &mut Framebuffer, x: i32, y: i32, color: Color) {
    if x < 0 || y < 0 || x >= fb.width() as i32 || y >= fb.height() as i32 {
        return;
    }
    // Con rotación la mezcla se aproxima escribiendo el color.
    if fb.rotation() != crate::framebuffer::Rotation::Deg0 {
        fb.set_pixel(x, y, color);
        return;
    }
    let bg = fb.get_phys(x as u32, y as u32);
    fb.set_pixel(x, y, bg.mix(color, f32::from(color.a) / 255.0));
}
