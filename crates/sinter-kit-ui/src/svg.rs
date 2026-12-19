//! Renderer SVG de la display list: vector escalable para juzgar a ojo y
//! como referencia de paridad para wgpu/canvas. Texturas = patrones SVG.

use crate::color::Color;
use crate::display::{Anchor, DisplayList, Paint, PathCmd, Shape, Stroke};
use std::fmt::Write as _;

struct Svg {
    defs: String,
    body: String,
    next_id: usize,
    font: String,
}

impl Svg {
    fn id(&mut self) -> usize {
        self.next_id += 1;
        self.next_id
    }
    fn paint(&mut self, paint: &Paint) -> String {
        match paint {
            Paint::Solid(c) => fill_attr(*c),
            Paint::Linear { from, to, stops } => {
                let id = self.id();
                let _ = write!(self.defs,
                    "<linearGradient id=\"g{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\">",
                    from.x, from.y, to.x, to.y);
                for s in stops {
                    let _ = write!(
                        self.defs,
                        "<stop offset=\"{:.3}\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>",
                        s.at,
                        s.color.to_hex(),
                        f32::from(s.color.a) / 255.0
                    );
                }
                self.defs.push_str("</linearGradient>");
                format!("fill=\"url(#g{id})\"")
            }
            Paint::Radial {
                center,
                radius,
                stops,
            } => {
                let id = self.id();
                let _ = write!(self.defs,
                    "<radialGradient id=\"g{id}\" gradientUnits=\"userSpaceOnUse\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\">",
                    center.x, center.y, radius);
                for s in stops {
                    let _ = write!(
                        self.defs,
                        "<stop offset=\"{:.3}\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>",
                        s.at,
                        s.color.to_hex(),
                        f32::from(s.color.a) / 255.0
                    );
                }
                self.defs.push_str("</radialGradient>");
                format!("fill=\"url(#g{id})\"")
            }
            Paint::Textured(tex) => {
                let id = self.id();
                self.defs
                    .push_str(&crate::svg_pattern::pattern_def(id, *tex));
                format!("fill=\"url(#p{id})\"")
            }
        }
    }
    fn shape(&mut self, shape: &Shape) {
        match shape {
            Shape::Path { cmds, fill, stroke } => {
                let mut d = String::new();
                for cmd in cmds {
                    match cmd {
                        PathCmd::Move(p) => {
                            let _ = write!(d, "M{:.1} {:.1}", p.x, p.y);
                        }
                        PathCmd::Line(p) => {
                            let _ = write!(d, "L{:.1} {:.1}", p.x, p.y);
                        }
                        PathCmd::Quad(c, p) => {
                            let _ = write!(d, "Q{:.1} {:.1} {:.1} {:.1}", c.x, c.y, p.x, p.y);
                        }
                        PathCmd::Cubic(a, b, p) => {
                            let _ = write!(
                                d,
                                "C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}",
                                a.x, a.y, b.x, b.y, p.x, p.y
                            );
                        }
                        PathCmd::Close => d.push('Z'),
                    }
                }
                let f = fill
                    .as_ref()
                    .map(|p| self.paint(p))
                    .unwrap_or_else(|| "fill=\"none\"".into());
                let s = stroke_attr(*stroke);
                let _ = write!(
                    self.body,
                    "<path d=\"{d}\" {f} {s} stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"
                );
            }
            Shape::Circle {
                center,
                radius,
                fill,
                stroke,
            } => {
                let f = fill
                    .as_ref()
                    .map(|p| self.paint(p))
                    .unwrap_or_else(|| "fill=\"none\"".into());
                let s = stroke_attr(*stroke);
                let _ = write!(
                    self.body,
                    "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" {f} {s}/>",
                    center.x, center.y, radius
                );
            }
            Shape::Ellipse {
                center,
                rx,
                ry,
                fill,
                stroke,
            } => {
                let f = fill
                    .as_ref()
                    .map(|p| self.paint(p))
                    .unwrap_or_else(|| "fill=\"none\"".into());
                let s = stroke_attr(*stroke);
                let _ = write!(
                    self.body,
                    "<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" {f} {s}/>",
                    center.x, center.y, rx, ry
                );
            }
            Shape::Rect {
                rect,
                radius,
                fill,
                stroke,
            } => {
                let f = fill
                    .as_ref()
                    .map(|p| self.paint(p))
                    .unwrap_or_else(|| "fill=\"none\"".into());
                let s = stroke_attr(*stroke);
                let _ = write!(self.body,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{:.1}\" {f} {s}/>",
                    rect.x, rect.y, rect.w, rect.h, radius);
            }
            Shape::Line { from, to, stroke } => {
                let _ = write!(self.body,
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"{:.3}\" stroke-width=\"{:.2}\" stroke-linecap=\"round\"/>",
                    from.x, from.y, to.x, to.y, stroke.color.to_hex(),
                    f32::from(stroke.color.a) / 255.0, stroke.width);
            }
            Shape::Text {
                pos,
                content,
                size,
                color,
                anchor,
                bold,
                letter_spacing,
            } => {
                let a = match anchor {
                    Anchor::Start => "start",
                    Anchor::Middle => "middle",
                    Anchor::End => "end",
                };
                let _ = write!(self.body,
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"{}\" font-size=\"{:.1}\" fill=\"{}\" fill-opacity=\"{:.3}\" text-anchor=\"{a}\"{} letter-spacing=\"{:.1}\">{}</text>",
                    pos.x, pos.y, self.font, size, color.to_hex(),
                    f32::from(color.a) / 255.0,
                    if *bold { " font-weight=\"700\"" } else { "" },
                    letter_spacing, escape(content));
            }
            Shape::Shadow {
                center,
                rx,
                ry,
                alpha,
            } => {
                let id = self.id();
                let _ = write!(self.defs,
                    "<filter id=\"f{id}\" x=\"-60%\" y=\"-60%\" width=\"220%\" height=\"220%\"><feGaussianBlur stdDeviation=\"{:.1}\"/></filter>",
                    (rx * 0.10).max(2.0));
                let _ = write!(self.body,
                    "<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"#000000\" fill-opacity=\"{:.3}\" filter=\"url(#f{id})\"/>",
                    center.x, center.y, rx, ry, alpha);
            }
            Shape::Layer { shapes, .. } => {
                for s in shapes {
                    self.shape(s);
                }
            }
            Shape::Clip {
                rect,
                radius,
                shapes,
            } => {
                let id = self.id();
                let _ = write!(self.defs,
                    "<clipPath id=\"c{id}\"><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{:.1}\"/></clipPath>",
                    rect.x, rect.y, rect.w, rect.h, radius);
                let _ = write!(self.body, "<g clip-path=\"url(#c{id})\">");
                for s in shapes {
                    self.shape(s);
                }
                self.body.push_str("</g>");
            }
        }
    }
}

fn fill_attr(c: Color) -> String {
    format!(
        "fill=\"{}\" fill-opacity=\"{:.3}\"",
        c.to_hex(),
        f32::from(c.a) / 255.0
    )
}

fn stroke_attr(stroke: Option<Stroke>) -> String {
    match stroke {
        Some(s) => format!(
            "stroke=\"{}\" stroke-opacity=\"{:.3}\" stroke-width=\"{:.2}\"",
            s.color.to_hex(),
            f32::from(s.color.a) / 255.0,
            s.width
        ),
        None => "stroke=\"none\"".into(),
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Renderiza la display list a un documento SVG autónomo y escalable.
#[must_use]
pub fn render_svg(dl: &DisplayList, font_family: &str) -> String {
    let mut svg = Svg {
        defs: String::new(),
        body: String::new(),
        next_id: 0,
        font: font_family.into(),
    };
    for shape in &dl.shapes {
        svg.shape(shape);
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.0} {:.0}\" width=\"{:.0}\" height=\"{:.0}\">\
         <defs>{}</defs>{}</svg>",
        dl.width, dl.height, dl.width, dl.height, svg.defs, svg.body
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::{Component, ComponentKind, KnobModel};
    use crate::draw_panel::draw_panel;
    use crate::panel::Panel;
    use crate::theme::Theme;
    #[test]
    fn panel_renders_svg() {
        let mut p = Panel::new("TEST");
        p.rows.push(vec![Component::new(
            "k",
            ComponentKind::Knob(KnobModel::ChickenHead),
        )]);
        let theme = Theme::classic_hardware();
        let svg = render_svg(&draw_panel(&p, &theme), &theme.font_family);
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("TEST"));
    }
}
