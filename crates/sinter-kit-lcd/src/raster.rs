//! Rasterizador framebuffer de la display list completa: rects
//! redondeados, círculos, elipses, líneas, paths (Bézier aplanadas),
//! texto 3x5, sombras, recorte redondeado anidable y capas.
//!
//! Todo píxel pasa por `Ctx::put`: cobertura del recorte (SDF de rect
//! redondeado, con antialiasing de borde de 1 px) y mezcla alfa sobre
//! lo ya pintado. Eso es lo que hace el glow: los gradientes radiales
//! con alfa de LED/pads se mezclan, sin pasada de blur. La sombra es
//! una elipse con caída suave de ancho ~10 % de rx (el `stdDeviation`
//! del renderer SVG), no una convolución gaussiana.
//!
//! Aproximaciones declaradas: sin antialiasing en paths/líneas/texto
//! (solo en bordes SDF: rect, círculo, elipse y recorte); trazo de
//! rect/círculo hacia dentro, no centrado; capas sin caché (se repinta
//! todo; la región sucia del framebuffer limita el flush, no el
//! raster); texto 3x5 sin negrita ni letter-spacing; en monocromo la
//! mezcla alfa se cuantiza a 1 bit por luminancia, así que el glow
//! aparece o no aparece, sin grises.

use crate::canvas::{Clip, Ctx};
use crate::font;
use crate::framebuffer::Framebuffer;
use crate::paint::Prepared;
pub use crate::prims::{draw_circle, draw_line, draw_text};
use crate::raster_fill::{ellipse, fill_poly, flatten_into, shadow};
use alloc::vec::Vec;
use sinter_kit_ui::display::{Anchor, DisplayList, Point, Shape, Stroke};

/// Pinta la display list escalada para caber en el framebuffer.
pub fn render_display_list(fb: &mut Framebuffer, list: &DisplayList) {
    let s =
        (fb.width() as f32 / list.width.max(1.0)).min(fb.height() as f32 / list.height.max(1.0));
    let mut ctx = Ctx {
        s,
        inv_s: 1.0 / s,
        ox: (fb.width() as f32 - list.width * s) / 2.0,
        oy: (fb.height() as f32 - list.height * s) / 2.0,
        clips: Vec::new(),
        scratch_pts: Vec::new(),
        scratch_ranges: Vec::new(),
        scratch_nodes: Vec::new(),
    };
    for shape in &list.shapes {
        draw_shape(fb, &mut ctx, shape);
    }
    // Dirty una vez por frame (bbox de la lista), no por píxel: el
    // raster de display list es repintado completo; los retoques
    // parciales van por prims/UI, que sí marcan por píxel.
    fb.mark_dirty_rect(
        ctx.ox.floor() as i32,
        ctx.oy.floor() as i32,
        (list.width * s).ceil() as i32,
        (list.height * s).ceil() as i32,
    );
}

pub(crate) fn lw(stroke: &Stroke, s: f32) -> f32 {
    (stroke.width * s).max(0.8)
}

fn draw_shape(fb: &mut Framebuffer, ctx: &mut Ctx, shape: &Shape) {
    match shape {
        Shape::Rect {
            rect,
            radius,
            fill,
            stroke,
        } => {
            let (x, y) = ctx.dev(Point::new(rect.x, rect.y));
            let clip = Clip {
                x,
                y,
                w: rect.w * ctx.s,
                h: rect.h * ctx.s,
                r: radius * ctx.s,
            };
            let prepared = fill.as_ref().map(Prepared::new);
            let (x0, y0, x1, y1) = ctx.range(fb, x, y, x + clip.w, y + clip.h);
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let d = clip.sdf(xx as f32 + 0.5, yy as f32 + 0.5);
                    if d > 0.5 {
                        continue;
                    }
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    match (stroke, &prepared) {
                        (Some(st), _) if d >= -lw(st, ctx.s) => {
                            ctx.put_cov(fb, xx, yy, st.color, cov);
                        }
                        (_, Some(p)) => ctx.paint(fb, xx, yy, p, cov),
                        _ => {}
                    }
                }
            }
        }
        Shape::Circle {
            center,
            radius,
            fill,
            stroke,
        } => {
            let (cx, cy) = ctx.dev(*center);
            let r = (radius * ctx.s).max(0.5);
            ellipse(fb, ctx, cx, cy, r, r, fill, *stroke);
        }
        Shape::Ellipse {
            center,
            rx,
            ry,
            fill,
            stroke,
        } => {
            let (cx, cy) = ctx.dev(*center);
            ellipse(
                fb,
                ctx,
                cx,
                cy,
                (rx * ctx.s).max(0.5),
                (ry * ctx.s).max(0.5),
                fill,
                *stroke,
            );
        }
        Shape::Line { from, to, stroke } => {
            let (x0, y0) = ctx.dev(*from);
            let (x1, y1) = ctx.dev(*to);
            let w = lw(stroke, ctx.s).round() as i32;
            draw_line(
                &mut |x, y, c| ctx.put(fb, x, y, c),
                x0 as i32,
                y0 as i32,
                x1 as i32,
                y1 as i32,
                w,
                stroke.color,
            );
        }
        Shape::Path { cmds, fill, stroke } => {
            let mut pts = core::mem::take(&mut ctx.scratch_pts);
            let mut ranges = core::mem::take(&mut ctx.scratch_ranges);
            flatten_into(cmds, &mut pts, &mut ranges);
            for &(start, end, closed) in &ranges {
                let poly = &pts[start..end];
                if let Some(p) = fill {
                    fill_poly(fb, ctx, poly, p);
                }
                if let Some(st) = stroke {
                    let w = lw(st, ctx.s).round() as i32;
                    let n = poly.len();
                    let segs = if closed { n } else { n.saturating_sub(1) };
                    for i in 0..segs {
                        let (x0, y0) = ctx.dev(poly[i]);
                        let (x1, y1) = ctx.dev(poly[(i + 1) % n]);
                        draw_line(
                            &mut |x, y, c| ctx.put(fb, x, y, c),
                            x0 as i32,
                            y0 as i32,
                            x1 as i32,
                            y1 as i32,
                            w,
                            st.color,
                        );
                    }
                }
            }
            ctx.scratch_pts = pts;
            ctx.scratch_ranges = ranges;
        }
        Shape::Text {
            pos,
            content,
            size,
            color,
            anchor,
            ..
        } => {
            let scale = ((size * ctx.s) / 5.0).round().max(1.0) as u32;
            let w = font::text_width(content, scale) as i32;
            let (mut x, y) = ctx.dev(*pos);
            match anchor {
                Anchor::Middle => x -= w as f32 / 2.0,
                Anchor::End => x -= w as f32,
                Anchor::Start => {}
            }
            draw_text(
                &mut |px, py, c| ctx.put(fb, px, py, c),
                x as i32,
                y as i32 - (5 * scale as i32) / 2,
                content,
                scale,
                *color,
            );
        }
        Shape::Shadow {
            center,
            rx,
            ry,
            alpha,
        } => shadow(fb, ctx, *center, *rx, *ry, *alpha),
        Shape::Clip {
            rect,
            radius,
            shapes,
        } => {
            let (x, y) = ctx.dev(Point::new(rect.x, rect.y));
            ctx.clips.push(Clip {
                x,
                y,
                w: rect.w * ctx.s,
                h: rect.h * ctx.s,
                r: radius * ctx.s,
            });
            for inner in shapes {
                draw_shape(fb, ctx, inner);
            }
            ctx.clips.pop();
        }
        Shape::Layer { shapes, .. } => {
            for inner in shapes {
                draw_shape(fb, ctx, inner);
            }
        }
    }
}
