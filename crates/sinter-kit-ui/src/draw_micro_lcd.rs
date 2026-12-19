//! Mini LCD a color con gráfica de envolvente (piezas micro).

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stop, Stroke};
use crate::draw_buttons::rr;
use crate::draw_micro::text;
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

/// Mini LCD a color: título, gráfica de envolvente con nodos y valores.
/// `value` = ataque, `value_r` = decay, `aux` = sustain de la curva.
#[must_use]
pub fn draw_mini_lcd(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let bezel = Rect::new(cell.x + 10.0, cell.y + 10.0, cell.w - 20.0, cell.h - 42.0);
    let screen = bezel.inset(6.0);
    let mut out = vec![contact_shadow(theme, bezel.center(), bezel.w / 2.0, 40.0)];
    out.push(rr(
        bezel,
        7.0,
        Some(Paint::lit(
            bezel.center(),
            bezel.w / 2.0,
            theme.light.direction(),
            Color::rgb(44, 42, 46),
            Color::rgb(14, 13, 16),
        )),
        Some(Stroke::new(Color::rgb(6, 6, 8), 1.3)),
    ));
    out.push(rr(
        screen,
        4.0,
        Some(Paint::Linear {
            from: Point::new(screen.x, screen.y),
            to: Point::new(screen.x, screen.y + screen.h),
            stops: vec![
                Stop::new(0.0, Color::rgb(24, 22, 34)),
                Stop::new(1.0, Color::rgb(10, 10, 16)),
            ],
        }),
        Some(Stroke::new(Color::rgb(0, 0, 0), 1.0)),
    ));
    let title = if comp.text.trim().is_empty() {
        "A.11 SYNTH"
    } else {
        comp.text.trim()
    };
    out.push(text(
        Point::new(screen.x + 8.0, screen.y + 16.0),
        title,
        11.5,
        Color::rgb(238, 236, 248),
        Anchor::Start,
        true,
    ));
    out.push(text(
        Point::new(screen.x + screen.w - 8.0, screen.y + 16.0),
        "120",
        11.0,
        Color::rgb(255, 170, 84),
        Anchor::End,
        true,
    ));
    // Rejilla tenue y envolvente ADSR con relleno translúcido.
    let plot = Rect::new(
        screen.x + 10.0,
        screen.y + 26.0,
        screen.w - 20.0,
        screen.h - 52.0,
    );
    for i in 0..=4 {
        let y = plot.y + plot.h * i as f32 / 4.0;
        out.push(Shape::Line {
            from: Point::new(plot.x, y),
            to: Point::new(plot.x + plot.w, y),
            stroke: Stroke::new(Color::rgba(170, 164, 210, 36), 1.0),
        });
    }
    let attack = 0.04 + comp.value.clamp(0.0, 1.0) * 0.30;
    let decay = attack + 0.10 + comp.value_r.clamp(0.0, 1.0) * 0.28;
    let sustain = comp.aux.clamp(0.05, 0.95);
    let pts = [
        (0.0, 0.0),
        (attack, 1.0),
        (decay, sustain),
        (0.78, sustain),
        (1.0, 0.0),
    ];
    let px = |t: f32, v: f32| Point::new(plot.x + plot.w * t, plot.y + plot.h * (1.0 - v));
    let mut fill_cmds = vec![PathCmd::Move(px(0.0, 0.0))];
    fill_cmds.extend(pts.iter().map(|&(t, v)| PathCmd::Line(px(t, v))));
    fill_cmds.push(PathCmd::Close);
    out.push(Shape::Path {
        cmds: fill_cmds,
        fill: Some(Paint::solid(theme.accent.with_alpha(52))),
        stroke: None,
    });
    out.push(Shape::Path {
        cmds: pts
            .iter()
            .enumerate()
            .map(|(i, &(t, v))| {
                if i == 0 {
                    PathCmd::Move(px(t, v))
                } else {
                    PathCmd::Line(px(t, v))
                }
            })
            .collect(),
        fill: None,
        stroke: Some(Stroke::new(Color::rgb(255, 178, 84), 2.2)),
    });
    for &(t, v) in &pts[1..4] {
        out.push(Shape::Circle {
            center: px(t, v),
            radius: 3.6,
            fill: Some(Paint::solid(Color::rgb(255, 214, 150))),
            stroke: Some(Stroke::new(Color::rgb(120, 70, 20), 1.0)),
        });
    }
    // Fila de valores bajo la gráfica, como en el hardware de referencia.
    for (i, v) in ["127", "0", "0", "0", "0"].iter().enumerate() {
        out.push(text(
            Point::new(
                plot.x + plot.w * (0.08 + 0.21 * i as f32),
                screen.y + screen.h - 8.0,
            ),
            v,
            10.5,
            Color::rgb(206, 200, 228),
            Anchor::Middle,
            false,
        ));
    }
    out.push(label(theme, cell, &comp.label));
    out
}
