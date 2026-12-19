//! Despacho de formas de la display list a la malla.

use crate::font;
use crate::geometry::{ellipse_poly, flatten, rounded_rect_poly};
use crate::tessellate::{intersect, Builder};
use crate::vertex::PaintData;
use sinter_kit_ui::display::{Anchor, Paint, Point, Shape, Stroke};

impl Builder {
    pub(crate) fn shape(&mut self, shape: &Shape) {
        match shape {
            Shape::Path { cmds, fill, stroke } => {
                for (poly, closed) in flatten(cmds) {
                    if let Some(paint) = fill {
                        let center = crate::tessellate::centroid(&poly);
                        self.fill_poly(&poly, &PaintData::from_paint(paint, center));
                    }
                    if let Some(st) = stroke {
                        self.stroke_line(&poly, closed, *st);
                    }
                }
            }
            Shape::Circle {
                center,
                radius,
                fill,
                stroke,
            } => self.ellipse(*center, *radius, *radius, fill, *stroke),
            Shape::Ellipse {
                center,
                rx,
                ry,
                fill,
                stroke,
            } => self.ellipse(*center, *rx, *ry, fill, *stroke),
            Shape::Rect {
                rect,
                radius,
                fill,
                stroke,
            } => {
                let poly = rounded_rect_poly(*rect, *radius);
                if let Some(paint) = fill {
                    self.fill_poly(&poly, &PaintData::from_paint(paint, rect.center()));
                }
                if let Some(st) = stroke {
                    self.stroke_line(&poly, true, *st);
                }
            }
            Shape::Line { from, to, stroke } => self.stroke_line(&[*from, *to], false, *stroke),
            Shape::Text {
                pos,
                content,
                size,
                color,
                anchor,
                bold,
                letter_spacing,
            } => {
                let width = font::text_width(content, *size, *letter_spacing);
                let x = match anchor {
                    Anchor::Start => pos.x,
                    Anchor::Middle => pos.x - width / 2.0,
                    Anchor::End => pos.x - width,
                };
                let stroke = Stroke::new(*color, size * if *bold { 0.15 } else { 0.1 });
                for line in font::text_polylines(content, x, pos.y, *size, *letter_spacing) {
                    let points: Vec<Point> =
                        line.into_iter().map(|(x, y)| Point::new(x, y)).collect();
                    self.stroke_line(&points, false, stroke);
                }
            }
            Shape::Shadow {
                center,
                rx,
                ry,
                alpha,
            } => {
                // Elipse con alfa centro→borde: difuminado sin blur pass.
                let paint = PaintData::shadow(*alpha);
                let poly = ellipse_poly(*center, *rx, *ry);
                let c = self.push_vertex(paint.vertex(*center));
                let base = self.mesh.vertices.len() as u32;
                for p in &poly {
                    self.mesh.vertices.push(paint.vertex_alpha(*p, 0.0));
                }
                for i in 0..poly.len() {
                    let a = base + i as u32;
                    let b = base + ((i + 1) % poly.len()) as u32;
                    self.mesh.indices.extend([c, a, b]);
                }
            }
            Shape::Clip { rect, shapes, .. } => {
                let previous = self.clip;
                self.set_clip(Some(intersect(previous, *rect)));
                for s in shapes {
                    self.shape(s);
                }
                self.set_clip(previous);
            }
            Shape::Layer { shapes, .. } => {
                for s in shapes {
                    self.shape(s);
                }
            }
        }
    }
    fn ellipse(
        &mut self,
        center: Point,
        rx: f32,
        ry: f32,
        fill: &Option<Paint>,
        stroke: Option<Stroke>,
    ) {
        let poly = ellipse_poly(center, rx, ry);
        if let Some(paint) = fill {
            self.fan(center, &poly, &PaintData::from_paint(paint, center));
        }
        if let Some(st) = stroke {
            // Anillo exterior/interior: sin discos de unión por punto.
            let paint = PaintData::solid(st.color);
            let outer = ellipse_poly(center, rx + st.width / 2.0, ry + st.width / 2.0);
            let inner = ellipse_poly(
                center,
                (rx - st.width / 2.0).max(0.1),
                (ry - st.width / 2.0).max(0.1),
            );
            let base = self.mesh.vertices.len() as u32;
            for p in outer.iter().chain(inner.iter()) {
                self.mesh.vertices.push(paint.vertex(*p));
            }
            let n = outer.len() as u32;
            for i in 0..n {
                let j = (i + 1) % n;
                self.mesh.indices.extend([base + i, base + n + i, base + j]);
                self.mesh
                    .indices
                    .extend([base + j, base + n + i, base + n + j]);
            }
        }
    }
}
