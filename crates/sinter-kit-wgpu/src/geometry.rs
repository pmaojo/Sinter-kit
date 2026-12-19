//! Geometría de teselación propia y mínima: aplanado de Bézier,
//! triangulación ear-clipping de polígonos simples y trazos con ancho.
//! Las siluetas de los modelos son simples por diseño (design §3.2).

use sinter_kit_ui::display::{PathCmd, Point};

/// Subpaths aplanados de un path: cada `Move` abre un subpath.
#[must_use]
pub fn flatten(cmds: &[PathCmd]) -> Vec<(Vec<Point>, bool)> {
    let mut out: Vec<(Vec<Point>, bool)> = Vec::new();
    let mut current: Vec<Point> = Vec::new();
    let mut start = Point::new(0.0, 0.0);
    let mut pos = start;
    let flush = |current: &mut Vec<Point>, closed: bool, out: &mut Vec<(Vec<Point>, bool)>| {
        if current.len() > 1 {
            out.push((std::mem::take(current), closed));
        } else {
            current.clear();
        }
    };
    for cmd in cmds {
        match *cmd {
            PathCmd::Move(p) => {
                flush(&mut current, false, &mut out);
                start = p;
                pos = p;
                current.push(p);
            }
            PathCmd::Line(p) => {
                pos = p;
                current.push(p);
            }
            PathCmd::Quad(c, p) => {
                subdivide_quad(pos, c, p, 0, &mut current);
                pos = p;
            }
            PathCmd::Cubic(a, b, p) => {
                subdivide_cubic(pos, a, b, p, 0, &mut current);
                pos = p;
            }
            PathCmd::Close => {
                if current.last().is_some_and(|l| *l != start) {
                    current.push(start);
                }
                flush(&mut current, true, &mut out);
                pos = start;
            }
        }
    }
    flush(&mut current, false, &mut out);
    out
}

fn flat_enough(a: Point, b: Point, c: Point) -> bool {
    let area = ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs();
    area < 0.6
}

fn subdivide_quad(a: Point, c: Point, b: Point, depth: u32, out: &mut Vec<Point>) {
    if depth > 8 || flat_enough(a, c, b) {
        out.push(b);
        return;
    }
    let m = |p: Point, q: Point| Point::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
    let (ac, cb) = (m(a, c), m(c, b));
    let mid = m(ac, cb);
    subdivide_quad(a, ac, mid, depth + 1, out);
    subdivide_quad(mid, cb, b, depth + 1, out);
}

fn subdivide_cubic(a: Point, c1: Point, c2: Point, b: Point, depth: u32, out: &mut Vec<Point>) {
    if depth > 8 || (flat_enough(a, c1, b) && flat_enough(a, c2, b)) {
        out.push(b);
        return;
    }
    let m = |p: Point, q: Point| Point::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
    let (a1, m12, b2) = (m(a, c1), m(c1, c2), m(c2, b));
    let (l, r) = (m(a1, m12), m(m12, b2));
    let mid = m(l, r);
    subdivide_cubic(a, a1, l, mid, depth + 1, out);
    subdivide_cubic(mid, r, b2, b, depth + 1, out);
}

fn cross(a: Point, b: Point, c: Point) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn signed_area(poly: &[Point]) -> f32 {
    let mut sum = 0.0;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    sum / 2.0
}

fn in_triangle(p: Point, a: Point, b: Point, c: Point) -> bool {
    let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
    let neg = d1 < -1e-6 || d2 < -1e-6 || d3 < -1e-6;
    let pos = d1 > 1e-6 || d2 > 1e-6 || d3 > 1e-6;
    !(neg && pos)
}

/// Triangula un polígono simple (cóncavo incluido) por ear-clipping.
/// Devuelve índices sobre `poly`. Polígono degenerado → vacío.
#[must_use]
pub fn triangulate(poly_in: &[Point]) -> Vec<u32> {
    let mut poly: Vec<Point> = poly_in.to_vec();
    if poly.len() > 1 && poly.first() == poly.last() {
        poly.pop();
    }
    // Quita duplicados consecutivos que rompen el ear-clipping.
    poly.dedup_by(|a, b| (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4);
    if poly.len() < 3 {
        return Vec::new();
    }
    let orient = if signed_area(&poly) < 0.0 { -1.0 } else { 1.0 };
    let mut idx: Vec<usize> = (0..poly.len()).collect();
    let mut out = Vec::with_capacity((poly.len() - 2) * 3);
    let mut guard = poly.len() * poly.len() + 16;
    while idx.len() > 3 && guard > 0 {
        guard -= 1;
        let mut clipped = false;
        for i in 0..idx.len() {
            let (ia, ib, ic) = (
                idx[(i + idx.len() - 1) % idx.len()],
                idx[i],
                idx[(i + 1) % idx.len()],
            );
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            if cross(a, b, c) * orient <= 1e-9 {
                continue; // reflexivo o colineal: no es oreja
            }
            let contains = idx
                .iter()
                .any(|&j| j != ia && j != ib && j != ic && in_triangle(poly[j], a, b, c));
            if contains {
                continue;
            }
            out.extend([ia as u32, ib as u32, ic as u32]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break; // polígono no simple: se entrega lo triangulado
        }
    }
    if idx.len() == 3 {
        out.extend([idx[0] as u32, idx[1] as u32, idx[2] as u32]);
    }
    out
}

/// Polígono de elipse/círculo con segmentos según tamaño.
#[must_use]
pub fn ellipse_poly(center: Point, rx: f32, ry: f32) -> Vec<Point> {
    let segments = ((rx.max(ry) * 1.6) as usize).clamp(20, 96);
    (0..segments)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / segments as f32;
            Point::new(center.x + rx * a.cos(), center.y + ry * a.sin())
        })
        .collect()
}

/// Polígono de rectángulo redondeado.
#[must_use]
pub fn rounded_rect_poly(rect: sinter_kit_ui::display::Rect, radius: f32) -> Vec<Point> {
    let r = radius.min(rect.w / 2.0).min(rect.h / 2.0).max(0.0);
    if r < 0.5 {
        return vec![
            Point::new(rect.x, rect.y),
            Point::new(rect.x + rect.w, rect.y),
            Point::new(rect.x + rect.w, rect.y + rect.h),
            Point::new(rect.x, rect.y + rect.h),
        ];
    }
    let corners = [
        (rect.x + rect.w - r, rect.y + r, -90.0f32),
        (rect.x + rect.w - r, rect.y + rect.h - r, 0.0),
        (rect.x + r, rect.y + rect.h - r, 90.0),
        (rect.x + r, rect.y + r, 180.0),
    ];
    let mut out = Vec::new();
    for (cx, cy, from) in corners {
        for i in 0..=5 {
            let a = (from + 90.0 * i as f32 / 5.0).to_radians();
            out.push(Point::new(cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triangulates_concave_star() {
        // Estrella de 5 puntas como polígono simple cóncavo.
        let center = Point::new(0.0, 0.0);
        let mut poly = Vec::new();
        for i in 0..10 {
            let r = if i % 2 == 0 { 50.0 } else { 22.0 };
            poly.push(Point::polar(center, r, i as f32 * 36.0));
        }
        let tris = triangulate(&poly);
        assert_eq!(tris.len(), (10 - 2) * 3);
    }
    #[test]
    fn flatten_cubic_and_close() {
        let cmds = [
            PathCmd::Move(Point::new(0.0, 0.0)),
            PathCmd::Cubic(
                Point::new(30.0, -40.0),
                Point::new(70.0, 40.0),
                Point::new(100.0, 0.0),
            ),
            PathCmd::Close,
        ];
        let subs = flatten(&cmds);
        assert_eq!(subs.len(), 1);
        assert!(subs[0].1);
        assert!(subs[0].0.len() > 4);
    }
}
