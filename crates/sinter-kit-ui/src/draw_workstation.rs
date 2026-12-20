//! Dibujo de la familia workstation: scrubber, menús de notas
//! (escala/edición/búsqueda) y sound readout. Todo con tokens del
//! tema, así `studio_dark` y el resto comparten geometría.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_editors::{editor_frame, editor_label};
use crate::editors::EditorDoc;
use crate::theme::Theme;

pub(crate) fn text(pos: Point, content: &str, size: f32, color: Color, anchor: Anchor) -> Shape {
    Shape::Text {
        pos,
        content: content.into(),
        size,
        color,
        anchor,
        bold: false,
        letter_spacing: 0.4,
    }
}

/// Área útil de la tira del scrubber (dibujo y gesto comparten).
#[must_use]
pub fn scrub_area(cell: Rect) -> Rect {
    Rect::new(cell.x + 18.0, cell.y + 34.0, cell.w - 36.0, cell.h - 62.0)
}

#[must_use]
pub fn draw_scrubber(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut out = editor_frame(theme, cell);
    let Some(EditorDoc::Scrubber(doc)) = &comp.editor else {
        return out;
    };
    let area = scrub_area(cell);
    let x_of = |beat: f32| area.x + (beat / doc.len_beats.max(1.0)) * area.w;
    out.push(Shape::Rect {
        rect: area,
        radius: 6.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 80))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    // Loop sombreado con llaves.
    if let Some((a, b)) = doc.loop_region {
        out.push(Shape::Rect {
            rect: Rect::new(x_of(a), area.y, x_of(b) - x_of(a), area.h),
            radius: 0.0,
            fill: Some(Paint::solid(theme.accent.with_alpha(42))),
            stroke: None,
        });
        for x in [x_of(a), x_of(b)] {
            out.push(Shape::Line {
                from: Point::new(x, area.y),
                to: Point::new(x, area.y + area.h),
                stroke: Stroke::new(theme.accent, 2.0),
            });
        }
    }
    // Regla de compases (4 beats) y cues con etiqueta.
    let mut beat = 0.0;
    while beat <= doc.len_beats {
        let x = x_of(beat);
        out.push(Shape::Line {
            from: Point::new(x, area.y + area.h - 10.0),
            to: Point::new(x, area.y + area.h),
            stroke: Stroke::new(theme.tick.with_alpha(160), 1.0),
        });
        out.push(text(
            Point::new(x + 3.0, area.y + 12.0),
            &format!("{}", (beat / 4.0) as u32 + 1),
            9.0,
            theme.label_dim,
            Anchor::Start,
        ));
        beat += 4.0;
    }
    for (i, cue) in doc.cues.iter().enumerate() {
        let x = x_of(cue.beat);
        let selected = doc.selected_cue == Some(i);
        out.push(Shape::Path {
            cmds: vec![
                PathCmd::Move(Point::new(x, area.y + 16.0)),
                PathCmd::Line(Point::new(x + 9.0, area.y + 20.0)),
                PathCmd::Line(Point::new(x, area.y + 24.0)),
                PathCmd::Close,
            ],
            fill: Some(Paint::solid(if selected {
                theme.accent
            } else {
                theme.label_dim
            })),
            stroke: None,
        });
        out.push(text(
            Point::new(x + 11.0, area.y + 24.0),
            &cue.label,
            10.0,
            if selected {
                theme.label
            } else {
                theme.label_dim
            },
            Anchor::Start,
        ));
    }
    // Cabezal con tirador de scrub.
    let x = x_of(doc.position_beats);
    out.push(Shape::Line {
        from: Point::new(x, area.y - 4.0),
        to: Point::new(x, area.y + area.h + 4.0),
        stroke: Stroke::new(theme.danger, 2.0),
    });
    out.push(Shape::Circle {
        center: Point::new(x, area.y + area.h / 2.0),
        radius: if doc.scrubbing() { 11.0 } else { 9.0 },
        fill: Some(Paint::solid(theme.panel_top.lighten(0.12))),
        stroke: Some(Stroke::new(theme.danger, 2.0)),
    });
    out.push(editor_label(theme, cell, &comp.label));
    out
}

#[must_use]
pub fn draw_sound_readout(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut out = editor_frame(theme, cell);
    let Some(EditorDoc::SoundReadout(doc)) = &comp.editor else {
        return out;
    };
    let color = if doc.warning() {
        theme.danger
    } else {
        theme.accent
    };
    out.push(text(
        Point::new(cell.x + 16.0, cell.y + 26.0),
        &doc.label,
        11.0,
        theme.label_dim,
        Anchor::Start,
    ));
    out.push(Shape::Text {
        pos: Point::new(cell.x + 16.0, cell.y + 74.0),
        content: doc.text(),
        size: 40.0,
        color,
        anchor: Anchor::Start,
        bold: true,
        letter_spacing: 0.5,
    });
    out.push(text(
        Point::new(cell.x + cell.w - 16.0, cell.y + 26.0),
        &format!("PK {}", doc.peak_text()),
        11.0,
        theme.label_dim,
        Anchor::End,
    ));
    // Barra de nivel con marca de pico.
    let bar = Rect::new(cell.x + 16.0, cell.y + 88.0, cell.w - 32.0, 10.0);
    out.push(Shape::Rect {
        rect: bar,
        radius: 5.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 90))),
        stroke: Some(Stroke::new(theme.panel_edge, 0.8)),
    });
    out.push(Shape::Rect {
        rect: Rect::new(bar.x, bar.y, bar.w * doc.normalized(doc.value), bar.h),
        radius: 5.0,
        fill: Some(Paint::solid(color.with_alpha(210))),
        stroke: None,
    });
    let peak_x = bar.x + bar.w * doc.normalized(doc.peak);
    out.push(Shape::Line {
        from: Point::new(peak_x, bar.y - 3.0),
        to: Point::new(peak_x, bar.y + bar.h + 3.0),
        stroke: Stroke::new(theme.label, 2.0),
    });
    // Sparkline de historia.
    if doc.history.len() > 1 {
        let area = Rect::new(cell.x + 16.0, cell.y + 108.0, cell.w - 32.0, cell.h - 124.0);
        let step = area.w / (doc.history.len() - 1) as f32;
        let cmds: Vec<PathCmd> = doc
            .history
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let p = Point::new(area.x + i as f32 * step, area.y + area.h * (1.0 - v));
                if i == 0 {
                    PathCmd::Move(p)
                } else {
                    PathCmd::Line(p)
                }
            })
            .collect();
        out.push(Shape::Path {
            cmds,
            fill: None,
            stroke: Some(Stroke::new(color.with_alpha(200), 1.6)),
        });
    }
    out
}
