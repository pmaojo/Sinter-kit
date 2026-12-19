//! Interpretación de comandos Canvas2D (solo wasm32).

use crate::canvas::CanvasRenderer;
use crate::pattern::{css, pattern, rounded_rect};
use crate::plan::Command;
use sinter_kit_ui::display::{Anchor, Paint, PathCmd, Stroke};
use web_sys::CanvasRenderingContext2d;

impl CanvasRenderer {
    pub(crate) fn apply_paint(&mut self, ctx: &CanvasRenderingContext2d, paint: &Paint) {
        match paint {
            Paint::Solid(c) => ctx.set_fill_style_str(&css(*c)),
            Paint::Linear { from, to, stops } => {
                let g = ctx.create_linear_gradient(
                    f64::from(from.x),
                    f64::from(from.y),
                    f64::from(to.x),
                    f64::from(to.y),
                );
                for s in stops {
                    let _ = g.add_color_stop(s.at, &css(s.color));
                }
                ctx.set_fill_style_canvas_gradient(&g);
            }
            Paint::Radial {
                center,
                radius,
                stops,
            } => {
                if let Ok(g) = ctx.create_radial_gradient(
                    f64::from(center.x),
                    f64::from(center.y),
                    0.0,
                    f64::from(center.x),
                    f64::from(center.y),
                    f64::from(*radius),
                ) {
                    for s in stops {
                        let _ = g.add_color_stop(s.at, &css(s.color));
                    }
                    ctx.set_fill_style_canvas_gradient(&g);
                }
            }
            Paint::Textured(tex) => {
                if let Some(pattern) = pattern(&mut self.patterns, ctx, *tex) {
                    ctx.set_fill_style_canvas_pattern(&pattern);
                }
            }
        }
    }

    pub(crate) fn fill_stroke(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        fill: &Option<Paint>,
        stroke: &Option<Stroke>,
    ) {
        if let Some(paint) = fill {
            self.apply_paint(ctx, paint);
            ctx.fill();
        }
        if let Some(st) = stroke {
            ctx.set_stroke_style_str(&css(st.color));
            ctx.set_line_width(f64::from(st.width));
            ctx.stroke();
        }
    }

    pub(crate) fn exec_one(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        cmd: &Command,
        scale: f64,
        ox: f64,
        oy: f64,
        font: &str,
    ) {
        let _ = ctx.set_transform(scale, 0.0, 0.0, scale, ox, oy);
        ctx.set_line_cap("round");
        ctx.set_line_join("round");
        match cmd {
            Command::Path { cmds, fill, stroke } => {
                ctx.begin_path();
                for c in cmds {
                    match c {
                        PathCmd::Move(p) => ctx.move_to(f64::from(p.x), f64::from(p.y)),
                        PathCmd::Line(p) => ctx.line_to(f64::from(p.x), f64::from(p.y)),
                        PathCmd::Quad(c, p) => ctx.quadratic_curve_to(
                            f64::from(c.x),
                            f64::from(c.y),
                            f64::from(p.x),
                            f64::from(p.y),
                        ),
                        PathCmd::Cubic(a, b, p) => ctx.bezier_curve_to(
                            f64::from(a.x),
                            f64::from(a.y),
                            f64::from(b.x),
                            f64::from(b.y),
                            f64::from(p.x),
                            f64::from(p.y),
                        ),
                        PathCmd::Close => ctx.close_path(),
                    }
                }
                self.fill_stroke(ctx, fill, stroke);
            }
            Command::Circle {
                center,
                radius,
                fill,
                stroke,
            } => {
                ctx.begin_path();
                let _ = ctx.arc(
                    f64::from(center.x),
                    f64::from(center.y),
                    f64::from(*radius),
                    0.0,
                    std::f64::consts::TAU,
                );
                self.fill_stroke(ctx, fill, stroke);
            }
            Command::Ellipse {
                center,
                rx,
                ry,
                fill,
                stroke,
            } => {
                ctx.begin_path();
                let _ = ctx.ellipse(
                    f64::from(center.x),
                    f64::from(center.y),
                    f64::from(*rx),
                    f64::from(*ry),
                    0.0,
                    0.0,
                    std::f64::consts::TAU,
                );
                self.fill_stroke(ctx, fill, stroke);
            }
            Command::Rect {
                rect,
                radius,
                fill,
                stroke,
            } => {
                ctx.begin_path();
                rounded_rect(ctx, *rect, *radius);
                self.fill_stroke(ctx, fill, stroke);
            }
            Command::Line { from, to, stroke } => {
                ctx.begin_path();
                ctx.move_to(f64::from(from.x), f64::from(from.y));
                ctx.line_to(f64::from(to.x), f64::from(to.y));
                ctx.set_stroke_style_str(&css(stroke.color));
                ctx.set_line_width(f64::from(stroke.width));
                ctx.stroke();
            }
            Command::Text {
                pos,
                content,
                size,
                color,
                anchor,
                bold,
                ..
            } => {
                // letter-spacing no tiene setter en web-sys: se omite en
                // canvas (diferencia visual menor, declarada).
                ctx.set_font(&format!(
                    "{} {}px {}",
                    if *bold { "700" } else { "400" },
                    size,
                    font
                ));
                ctx.set_text_align(match anchor {
                    Anchor::Start => "left",
                    Anchor::Middle => "center",
                    Anchor::End => "right",
                });
                ctx.set_fill_style_str(&css(*color));
                let _ = ctx.fill_text(content, f64::from(pos.x), f64::from(pos.y));
            }
            Command::Shadow {
                center,
                rx,
                ry,
                alpha,
            } => {
                ctx.save();
                let _ = ctx.translate(f64::from(center.x), f64::from(center.y));
                let _ = ctx.scale(f64::from(*rx), f64::from(*ry));
                if let Ok(g) = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, 1.0) {
                    let _ = g.add_color_stop(0.0, &format!("rgba(0,0,0,{alpha:.3})"));
                    let _ = g.add_color_stop(1.0, "rgba(0,0,0,0)");
                    ctx.set_fill_style_canvas_gradient(&g);
                    ctx.begin_path();
                    let _ = ctx.arc(0.0, 0.0, 1.0, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
                ctx.restore();
            }
            Command::ClipPush { rect, radius } => {
                ctx.save();
                ctx.begin_path();
                rounded_rect(ctx, *rect, *radius);
                ctx.clip();
            }
            Command::ClipPop => ctx.restore(),
            Command::LayerStart { .. } | Command::LayerEnd => {}
        }
    }
}
