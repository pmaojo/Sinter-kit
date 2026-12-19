//! Rellenos del rasterizador: elipse/círculo, sombra con caída suave
//! y paths (aplanado Bézier + scanline). Todo escribe vía `Ctx::put`,
//! así que recorte y alfa se aplican igual que en el resto.

use crate::canvas::Ctx;
use crate::framebuffer::Framebuffer;
use crate::paint::Prepared;
use alloc::vec::Vec;
use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Paint, PathCmd, Point, Stroke};

#[allow(clippy::too_many_arguments)]
pub(crate) fn ellipse(
    fb: &mut Framebuffer,
    ctx: &Ctx,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    fill: &Option<Paint>,
    stroke: Option<Stroke>,
) {
    let prepared = fill.as_ref().map(Prepared::new);
    let m = rx.min(ry);
    let q_out = (1.0 + 0.5 / m).powi(2);
    let (x0, y0, x1, y1) = ctx.range(fb, cx - rx, cy - ry, cx + rx, cy + ry);
    let (inv_rx, inv_ry) = (1.0 / rx, 1.0 / ry);
    for yy in y0..y1 {
        let qy = ((yy as f32 + 0.5 - cy) * inv_ry).powi(2);
        for xx in x0..x1 {
            let q = ((xx as f32 + 0.5 - cx) * inv_rx).powi(2) + qy;
            if q > q_out {
                continue;
            }
            // Distancia aproximada al borde (exacta en círculo); la
            // raíz solo hace falta en la banda de borde/trazo.
            let d = (q.sqrt() - 1.0) * m;
            let cov = (0.5 - d).clamp(0.0, 1.0);
            match (stroke, &prepared) {
                (Some(st), _) if d >= -crate::raster::lw(&st, ctx.s) => {
                    ctx.put_cov(fb, xx, yy, st.color, cov)
                }
                (_, Some(p)) => ctx.paint(fb, xx, yy, p, cov),
                _ => {}
            }
        }
    }
}

pub(crate) fn shadow(fb: &mut Framebuffer, ctx: &Ctx, center: Point, rx: f32, ry: f32, alpha: f32) {
    let (cx, cy) = ctx.dev(center);
    let (rx, ry) = ((rx * ctx.s).max(0.5), (ry * ctx.s).max(0.5));
    // Ancho de caída: el stdDeviation del SVG (10 % de rx), mínimo 1,5 px.
    let blur = (0.10 * rx).max(1.5);
    let (x0, y0, x1, y1) = ctx.range(
        fb,
        cx - rx - blur,
        cy - ry - blur,
        cx + rx + blur,
        cy + ry + blur,
    );
    let (inv_rx, inv_ry) = (1.0 / rx, 1.0 / ry);
    for yy in y0..y1 {
        let qy = ((yy as f32 + 0.5 - cy) * inv_ry).powi(2);
        for xx in x0..x1 {
            let q = ((xx as f32 + 0.5 - cx) * inv_rx).powi(2) + qy;
            let m = rx.min(ry);
            if q >= (1.0 + blur / m).powi(2) {
                continue;
            }
            let e = if q <= (1.0 - blur / m).max(0.0).powi(2) {
                -blur // interior pleno: alfa completa sin raíz
            } else {
                (q.sqrt() - 1.0) * m // px fuera del borde
            };
            let t = (0.5 - e / (2.0 * blur)).clamp(0.0, 1.0);
            let a = alpha * t * t * (3.0 - 2.0 * t); // smoothstep
            if a > 0.003 {
                ctx.put(fb, xx, yy, Color::rgba(0, 0, 0, (a * 255.0) as u8));
            }
        }
    }
}

/// Aplana Bézier a polilíneas en buffers del caller (sin asignar):
/// `ranges` guarda (inicio, fin, cerrada) de cada subpath en `pts`.
pub(crate) fn flatten_into(
    cmds: &[PathCmd],
    pts: &mut Vec<Point>,
    ranges: &mut Vec<(usize, usize, bool)>,
) {
    pts.clear();
    ranges.clear();
    let mut start = 0usize;
    let mut pos = Point::new(0.0, 0.0);
    let mut close = |pts: &Vec<Point>, ranges: &mut Vec<(usize, usize, bool)>, closed: bool| {
        if pts.len() - start > 1 {
            ranges.push((start, pts.len(), closed));
        }
        start = pts.len();
    };
    for cmd in cmds {
        match *cmd {
            PathCmd::Move(p) => {
                close(pts, ranges, false);
                pts.push(p);
                pos = p;
            }
            PathCmd::Line(p) => {
                pts.push(p);
                pos = p;
            }
            PathCmd::Quad(c, p) => {
                for i in 1..=8 {
                    let t = i as f32 / 8.0;
                    let u = 1.0 - t;
                    pts.push(Point::new(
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
                    pts.push(Point::new(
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
            PathCmd::Close => close(pts, ranges, true),
        }
    }
    close(pts, ranges, false);
}

pub(crate) fn fill_poly(fb: &mut Framebuffer, ctx: &mut Ctx, poly: &[Point], paint: &Paint) {
    let paint = &Prepared::new(paint);
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in poly {
        let (x, y) = ctx.dev(*p);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let (bx0, by0, bx1, by1) = ctx.range(fb, min_x, min_y, max_x, max_y);
    let mut nodes = core::mem::take(&mut ctx.scratch_nodes);
    for y in by0..by1 {
        nodes.clear();
        let yc = y as f32 + 0.5;
        for i in 0..poly.len() {
            let (x0, y0) = ctx.dev(poly[i]);
            let (x1, y1) = ctx.dev(poly[(i + 1) % poly.len()]);
            if (y0 <= yc && y1 > yc) || (y1 <= yc && y0 > yc) {
                nodes.push(x0 + (yc - y0) / (y1 - y0) * (x1 - x0));
            }
        }
        nodes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
        for pair in nodes.as_chunks::<2>().0 {
            let xa = (pair[0].ceil() as i32).max(bx0);
            let xb = (pair[1].floor() as i32).min(bx1 - 1);
            for x in xa..=xb {
                ctx.paint(fb, x, y, paint, 1.0);
            }
        }
    }
    ctx.scratch_nodes = nodes;
}
