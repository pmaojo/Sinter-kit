//! Huella (validez de capa cacheada) y censo (paridad entre renderers).
use crate::color::Color;
use crate::display::{DisplayList, Paint, PathCmd, Shape, Texture};
struct Hasher(u64);
impl Hasher {
    fn mix(&mut self, v: u64) {
        self.0 ^= v.wrapping_add(0x9e37_79b9_7f4a_7c15);
        self.0 = self.0.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        self.0 ^= self.0 >> 27;
    }
    fn f32(&mut self, v: f32) {
        self.mix(u64::from(v.to_bits()));
    }
    fn color(&mut self, c: Color) {
        self.mix(
            u64::from(c.r) | u64::from(c.g) << 8 | u64::from(c.b) << 16 | u64::from(c.a) << 24,
        );
    }
    fn fill_stroke(&mut self, fill: &Option<Paint>, stroke: &Option<crate::display::Stroke>) {
        if let Some(p) = fill {
            self.paint(p);
        }
        if let Some(st) = stroke {
            self.color(st.color);
            self.f32(st.width);
        }
    }
    fn paint(&mut self, p: &Paint) {
        match p {
            Paint::Solid(c) => {
                self.mix(1);
                self.color(*c);
            }
            Paint::Linear { from, to, stops } => {
                self.mix(2);
                self.f32(from.x);
                self.f32(from.y);
                self.f32(to.x);
                self.f32(to.y);
                for s in stops {
                    self.f32(s.at);
                    self.color(s.color);
                }
            }
            Paint::Radial {
                center,
                radius,
                stops,
            } => {
                self.mix(3);
                self.f32(center.x);
                self.f32(center.y);
                self.f32(*radius);
                for s in stops {
                    self.f32(s.at);
                    self.color(s.color);
                }
            }
            Paint::Textured(t) => {
                self.mix(4);
                match t {
                    Texture::Knurl { base, pitch } | Texture::Ribbed { base, pitch } => {
                        self.color(*base);
                        self.f32(*pitch);
                    }
                    Texture::Brushed { base } | Texture::Paper { base } => self.color(*base),
                }
            }
        }
    }
    fn shape(&mut self, s: &Shape) {
        match s {
            Shape::Path { cmds, fill, stroke } => {
                self.mix(10);
                for c in cmds {
                    match c {
                        PathCmd::Move(p) | PathCmd::Line(p) => {
                            self.f32(p.x);
                            self.f32(p.y);
                        }
                        PathCmd::Quad(a, b) => {
                            self.f32(a.x);
                            self.f32(a.y);
                            self.f32(b.x);
                            self.f32(b.y);
                        }
                        PathCmd::Cubic(a, b, c) => {
                            self.f32(a.x);
                            self.f32(a.y);
                            self.f32(b.x);
                            self.f32(b.y);
                            self.f32(c.x);
                            self.f32(c.y);
                        }
                        PathCmd::Close => self.mix(99),
                    }
                }
                self.fill_stroke(fill, stroke);
            }
            Shape::Circle {
                center,
                radius,
                fill,
                stroke,
            } => {
                self.mix(11);
                self.f32(center.x);
                self.f32(center.y);
                self.f32(*radius);
                self.fill_stroke(fill, stroke);
            }
            Shape::Ellipse {
                center,
                rx,
                ry,
                fill,
                stroke,
            } => {
                self.mix(12);
                self.f32(center.x);
                self.f32(center.y);
                self.f32(*rx);
                self.f32(*ry);
                self.fill_stroke(fill, stroke);
            }
            Shape::Rect {
                rect,
                radius,
                fill,
                stroke,
            } => {
                self.mix(13);
                self.f32(rect.x);
                self.f32(rect.y);
                self.f32(rect.w);
                self.f32(rect.h);
                self.f32(*radius);
                self.fill_stroke(fill, stroke);
            }
            Shape::Line { from, to, stroke } => {
                self.mix(14);
                self.f32(from.x);
                self.f32(from.y);
                self.f32(to.x);
                self.f32(to.y);
                self.color(stroke.color);
                self.f32(stroke.width);
            }
            Shape::Text {
                pos,
                content,
                size,
                color,
                ..
            } => {
                self.mix(15);
                self.f32(pos.x);
                self.f32(pos.y);
                self.f32(*size);
                self.color(*color);
                for b in content.bytes() {
                    self.mix(u64::from(b));
                }
            }
            Shape::Shadow {
                center,
                rx,
                ry,
                alpha,
            } => {
                self.mix(16);
                self.f32(center.x);
                self.f32(center.y);
                self.f32(*rx);
                self.f32(*ry);
                self.f32(*alpha);
            }
            Shape::Clip { rect, shapes, .. } => {
                self.mix(17);
                self.f32(rect.x);
                self.f32(rect.y);
                self.f32(rect.w);
                self.f32(rect.h);
                for s in shapes {
                    self.shape(s);
                }
            }
            Shape::Layer { id, shapes, .. } => {
                self.mix(18);
                for b in id.bytes() {
                    self.mix(u64::from(b));
                }
                for s in shapes {
                    self.shape(s);
                }
            }
        }
    }
}
/// Huella estable de una lista de formas (capa o panel entero).
#[must_use]
pub fn fingerprint(shapes: &[Shape]) -> u64 {
    let mut h = Hasher(0xcbf2_9ce4_8422_2325);
    for s in shapes {
        h.shape(s);
    }
    h.0
}
/// Conteo de primitivas por tipo, aplanando capas y recortes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Census {
    pub paths: usize,
    pub circles: usize,
    pub ellipses: usize,
    pub rects: usize,
    pub lines: usize,
    pub texts: usize,
    pub shadows: usize,
    pub clips: usize,
    pub layers: usize,
    pub static_layers: usize,
}
impl Census {
    #[must_use]
    pub fn total(&self) -> usize {
        self.paths
            + self.circles
            + self.ellipses
            + self.rects
            + self.lines
            + self.texts
            + self.shadows
    }
    fn add(&mut self, s: &Shape) {
        match s {
            Shape::Path { .. } => self.paths += 1,
            Shape::Circle { .. } => self.circles += 1,
            Shape::Ellipse { .. } => self.ellipses += 1,
            Shape::Rect { .. } => self.rects += 1,
            Shape::Line { .. } => self.lines += 1,
            Shape::Text { .. } => self.texts += 1,
            Shape::Shadow { .. } => self.shadows += 1,
            Shape::Clip { shapes, .. } => {
                self.clips += 1;
                for s in shapes {
                    self.add(s);
                }
            }
            Shape::Layer {
                dynamic, shapes, ..
            } => {
                self.layers += 1;
                if !dynamic {
                    self.static_layers += 1;
                }
                for s in shapes {
                    self.add(s);
                }
            }
        }
    }
}
/// Censo de la display list completa.
#[must_use]
pub fn census(dl: &DisplayList) -> Census {
    let mut c = Census::default();
    for s in &dl.shapes {
        c.add(s);
    }
    c
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::{Component, ComponentKind, KnobModel};
    use crate::draw_panel::draw_panel;
    use crate::panel::Panel;
    use crate::theme::Theme;
    #[test]
    fn fingerprint_changes_only_with_value() {
        let mut p = Panel::new("T");
        p.rows.push(vec![Component::new(
            "k",
            ComponentKind::Knob(KnobModel::ChickenHead),
        )]);
        let theme = Theme::classic_hardware();
        let a = draw_panel(&p, &theme);
        let b = draw_panel(&p, &theme);
        assert_eq!(fingerprint(&a.shapes), fingerprint(&b.shapes));
        p.rows[0][0].value = 0.9;
        let c = draw_panel(&p, &theme);
        assert_ne!(fingerprint(&a.shapes), fingerprint(&c.shapes));
        // La capa estática no cambia al girar el knob: se puede cachear.
        assert_eq!(fingerprint(&a.shapes[..1]), fingerprint(&c.shapes[..1]));
        let cen = census(&a);
        assert_eq!(cen.static_layers, 1);
        assert_eq!(cen.layers, 2);
        assert!(cen.total() > 10);
    }
}
