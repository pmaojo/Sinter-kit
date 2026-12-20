//! Dibujo del plot genérico: marco hundido, rejilla, referencia,
//! curva con relleno o barras, y etiquetas de eje.

use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_editors::editor_frame;
use crate::draw_util::label;
use crate::editors::EditorDoc;
use crate::plot::PlotDoc;
use crate::theme::Theme;

#[must_use]
pub fn draw_plot(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = PlotDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::Plot(doc)) => doc,
        _ => &fallback,
    };
    let frame = Rect::new(cell.x + 6.0, cell.y + 6.0, cell.w - 12.0, cell.h - 40.0);
    let mut out = editor_frame(theme, frame);
    let plot = Rect::new(
        frame.x + 34.0,
        frame.y + 24.0,
        frame.w - 48.0,
        frame.h - 52.0,
    );
    let px = |x: f32, y: f32| {
        Point::new(
            plot.x + plot.w * x.clamp(0.0, 1.0),
            plot.y + plot.h * (1.0 - y.clamp(0.0, 1.0)),
        )
    };
    // Rejilla tenue 4×4 con el color de ticks del tema.
    for i in 0..=4 {
        let t = i as f32 / 4.0;
        let grid = Stroke::new(theme.tick.with_alpha(46), 1.0);
        out.push(Shape::Line {
            from: px(t, 0.0),
            to: px(t, 1.0),
            stroke: grid,
        });
        out.push(Shape::Line {
            from: px(0.0, t),
            to: px(1.0, t),
            stroke: grid,
        });
    }
    if let Some(y) = doc.reference_y {
        out.push(Shape::Line {
            from: px(0.0, y),
            to: px(1.0, y),
            stroke: Stroke::new(theme.label_dim.with_alpha(120), 1.0),
        });
    }
    if doc.bars {
        let n = doc.points.len().max(1) as f32;
        let bar_w = (plot.w / n) * 0.62;
        for &(x, y) in &doc.points {
            let top = px(x, y);
            out.push(Shape::Rect {
                rect: Rect::new(top.x - bar_w / 2.0, top.y, bar_w, plot.y + plot.h - top.y),
                radius: 2.0,
                fill: Some(Paint::solid(theme.accent.with_alpha(210))),
                stroke: None,
            });
        }
    } else if doc.points.len() > 1 {
        let mut fill = vec![PathCmd::Move(px(doc.points[0].0, 0.0))];
        fill.extend(doc.points.iter().map(|&(x, y)| PathCmd::Line(px(x, y))));
        fill.push(PathCmd::Line(px(doc.points[doc.points.len() - 1].0, 0.0)));
        fill.push(PathCmd::Close);
        out.push(Shape::Path {
            cmds: fill,
            fill: Some(Paint::solid(theme.accent.with_alpha(44))),
            stroke: None,
        });
        out.push(Shape::Path {
            cmds: doc
                .points
                .iter()
                .enumerate()
                .map(|(i, &(x, y))| {
                    if i == 0 {
                        PathCmd::Move(px(x, y))
                    } else {
                        PathCmd::Line(px(x, y))
                    }
                })
                .collect(),
            fill: None,
            stroke: Some(Stroke::new(theme.accent, 2.2)),
        });
    }
    let text = |pos: Point, content: &str, anchor: Anchor, color| Shape::Text {
        pos,
        content: content.into(),
        size: 10.0,
        color,
        anchor,
        bold: false,
        letter_spacing: 0.3,
    };
    if !doc.title.is_empty() {
        out.push(text(
            Point::new(frame.x + 12.0, frame.y + 17.0),
            &doc.title,
            Anchor::Start,
            theme.label,
        ));
    }
    if !doc.y_label.is_empty() {
        out.push(text(
            Point::new(frame.x + 8.0, plot.y + 10.0),
            &doc.y_label,
            Anchor::Start,
            theme.label_dim,
        ));
    }
    if !doc.x_label.is_empty() {
        out.push(text(
            Point::new(plot.x + plot.w, frame.y + frame.h - 8.0),
            &doc.x_label,
            Anchor::End,
            theme.label_dim,
        ));
    }
    out.push(label(theme, cell, &comp.label));
    out
}
