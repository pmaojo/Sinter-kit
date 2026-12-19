//! Display list → malla de triángulos por capa, con lotes por recorte.
//! Sin GPU: testeable headless y medible (coste de teselación).

use crate::geometry::{ellipse_poly, triangulate};
use crate::vertex::{PaintData, Vertex};
use sinter_kit_ui::display::{DisplayList, Point, Rect, Shape, Stroke};

/// Lote de índices con un mismo recorte (scissor en el renderer).
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub clip: Option<Rect>,
    pub index_start: u32,
    pub index_count: u32,
}

/// Malla teselada de una capa.
#[derive(Debug, Default, Clone)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub batches: Vec<Batch>,
}

pub(crate) struct Builder {
    pub(crate) mesh: Mesh,
    pub(crate) clip: Option<Rect>,
    pub(crate) batch_start: u32,
}

impl Builder {
    fn new() -> Self {
        Self {
            mesh: Mesh::default(),
            clip: None,
            batch_start: 0,
        }
    }
    pub(crate) fn set_clip(&mut self, clip: Option<Rect>) {
        if clip != self.clip {
            self.flush_batch();
            self.clip = clip;
        }
    }
    fn flush_batch(&mut self) {
        let end = self.mesh.indices.len() as u32;
        if end > self.batch_start {
            self.mesh.batches.push(Batch {
                clip: self.clip,
                index_start: self.batch_start,
                index_count: end - self.batch_start,
            });
            self.batch_start = end;
        }
    }
    pub(crate) fn push_vertex(&mut self, v: Vertex) -> u32 {
        self.mesh.vertices.push(v);
        (self.mesh.vertices.len() - 1) as u32
    }
    fn triangle(&mut self, a: Vertex, b: Vertex, c: Vertex) {
        let base = self.mesh.vertices.len() as u32;
        self.mesh.vertices.extend([a, b, c]);
        self.mesh.indices.extend([base, base + 1, base + 2]);
    }
    /// Rellena un polígono simple con el paint dado.
    pub(crate) fn fill_poly(&mut self, poly: &[Point], paint: &PaintData) {
        if poly.len() < 3 {
            return;
        }
        let base = self.mesh.vertices.len() as u32;
        for p in poly {
            self.mesh.vertices.push(paint.vertex(*p));
        }
        for i in triangulate(poly) {
            self.mesh.indices.push(base + i);
        }
    }
    /// Abanico desde el centro (círculos/elipses: paint radial exacto).
    pub(crate) fn fan(&mut self, center: Point, poly: &[Point], paint: &PaintData) {
        let c = self.push_vertex(paint.vertex(center));
        let base = self.mesh.vertices.len() as u32;
        for p in poly {
            self.mesh.vertices.push(paint.vertex(*p));
        }
        for i in 0..poly.len() {
            let a = base + i as u32;
            let b = base + ((i + 1) % poly.len()) as u32;
            self.mesh.indices.extend([c, a, b]);
        }
    }
    /// Disco de unión/extremo con segmentos según radio (no 20 fijos).
    pub(crate) fn disc(&mut self, center: Point, radius: f32, paint: &PaintData) {
        let segments = ((radius * 3.0) as usize).clamp(6, 20);
        let poly: Vec<Point> = (0..segments)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / segments as f32;
                Point::new(center.x + radius * a.cos(), center.y + radius * a.sin())
            })
            .collect();
        self.fan(center, &poly, paint);
    }
    /// Trazo con ancho: quads por segmento y discos en uniones/extremos.
    pub(crate) fn stroke_line(&mut self, points: &[Point], closed: bool, stroke: Stroke) {
        if points.len() < 2 {
            if let Some(p) = points.first() {
                let paint = PaintData::solid(stroke.color);
                self.fan(
                    *p,
                    &ellipse_poly(*p, stroke.width / 2.0, stroke.width / 2.0),
                    &paint,
                );
            }
            return;
        }
        let paint = PaintData::solid(stroke.color);
        let half = stroke.width / 2.0;
        let n = if closed {
            points.len()
        } else {
            points.len() - 1
        };
        for i in 0..n {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-6 {
                continue;
            }
            let (nx, ny) = (-dy / len * half, dx / len * half);
            let quad = [
                Point::new(a.x + nx, a.y + ny),
                Point::new(a.x - nx, a.y - ny),
                Point::new(b.x - nx, b.y - ny),
                Point::new(b.x + nx, b.y + ny),
            ];
            self.triangle(
                paint.vertex(quad[0]),
                paint.vertex(quad[1]),
                paint.vertex(quad[2]),
            );
            self.triangle(
                paint.vertex(quad[0]),
                paint.vertex(quad[2]),
                paint.vertex(quad[3]),
            );
        }
        for p in points {
            self.disc(*p, half, &paint);
        }
    }
}

pub(crate) fn centroid(poly: &[Point]) -> Point {
    if poly.is_empty() {
        return Point::new(0.0, 0.0);
    }
    let n = poly.len() as f32;
    Point::new(
        poly.iter().map(|p| p.x).sum::<f32>() / n,
        poly.iter().map(|p| p.y).sum::<f32>() / n,
    )
}

pub(crate) fn intersect(a: Option<Rect>, b: Rect) -> Rect {
    match a {
        None => b,
        Some(a) => {
            let x = a.x.max(b.x);
            let y = a.y.max(b.y);
            let right = (a.x + a.w).min(b.x + b.w);
            let bottom = (a.y + a.h).min(b.y + b.h);
            Rect::new(x, y, (right - x).max(0.0), (bottom - y).max(0.0))
        }
    }
}

/// Tesela una lista de formas (una capa) a malla.
#[must_use]
pub fn tessellate(shapes: &[Shape]) -> Mesh {
    let mut builder = Builder::new();
    for shape in shapes {
        builder.shape(shape);
    }
    builder.flush_batch();
    builder.mesh
}

/// Tesela la display list entera como una sola malla (sin caché).
#[must_use]
pub fn tessellate_list(dl: &DisplayList) -> Mesh {
    tessellate(&dl.shapes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sinter_kit_ui::component::{Component, ComponentKind, KnobModel};
    use sinter_kit_ui::draw_panel::draw_panel;
    use sinter_kit_ui::fingerprint::census;
    use sinter_kit_ui::panel::Panel;
    use sinter_kit_ui::theme::Theme;

    #[test]
    fn demo_panel_tessellates_with_clip_batch() {
        let mut p = Panel::new("SINTER KIT");
        p.rows.push(vec![
            Component::new("k", ComponentKind::Knob(KnobModel::StarBakelite)),
            Component::new("vu", ComponentKind::VuTwin),
        ]);
        let dl = draw_panel(&p, &Theme::classic_hardware());
        let mesh = tessellate_list(&dl);
        assert!(mesh.vertices.len() > 500);
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(mesh.batches.iter().any(|b| b.clip.is_some()));
        assert!(census(&dl).total() > 50);
        // Índices dentro de rango.
        assert!(mesh
            .indices
            .iter()
            .all(|i| (*i as usize) < mesh.vertices.len()));
    }
}
