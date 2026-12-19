//! Ayudantes compartidos de editores: marco, regla de compases, playhead.

use crate::color::Color;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::editors::BeatView;
use crate::theme::Theme;

/// Alto de la regla superior en los tres editores.
pub const RULER_H: f32 = 22.0;

/// Marco hundido del área de edición con borde y luz superior.
#[must_use]
pub fn editor_frame(theme: &Theme, cell: Rect) -> Vec<Shape> {
    let bg = theme.panel_bottom.darken(0.35);
    vec![
        Shape::Rect {
            rect: cell,
            radius: 8.0,
            fill: Some(Paint::Linear {
                from: Point::new(cell.x, cell.y),
                to: Point::new(cell.x, cell.y + cell.h),
                stops: vec![
                    Stop::new(0.0, bg.darken(0.25)),
                    Stop::new(0.15, bg),
                    Stop::new(1.0, bg.lighten(0.05)),
                ],
            }),
            stroke: Some(Stroke::new(theme.panel_edge, 1.5)),
        },
        // Hundido: sombra interior arriba, luz en el canto inferior.
        Shape::Line {
            from: Point::new(cell.x + 8.0, cell.y + 1.6),
            to: Point::new(cell.x + cell.w - 8.0, cell.y + 1.6),
            stroke: Stroke::new(Color::rgba(0, 0, 0, (150.0 * theme.relief) as u8), 2.0),
        },
        Shape::Line {
            from: Point::new(cell.x + 8.0, cell.y + cell.h - 1.4),
            to: Point::new(cell.x + cell.w - 8.0, cell.y + cell.h - 1.4),
            stroke: Stroke::new(Color::rgba(255, 255, 255, (44.0 * theme.relief) as u8), 1.2),
        },
    ]
}

/// Regla de compases sobre el área `area` (x ya descontado el gutter).
#[must_use]
pub fn beat_ruler(theme: &Theme, area: Rect, view: &BeatView) -> Vec<Shape> {
    let mut shapes = vec![
        Shape::Rect {
            rect: Rect::new(area.x, area.y, area.w, RULER_H),
            radius: 0.0,
            fill: Some(Paint::Linear {
                from: Point::new(area.x, area.y),
                to: Point::new(area.x, area.y + RULER_H),
                stops: vec![
                    Stop::new(0.0, theme.panel_top.lighten(0.06)),
                    Stop::new(1.0, theme.panel_top.darken(0.28)),
                ],
            }),
            stroke: None,
        },
        Shape::Line {
            from: Point::new(area.x, area.y + RULER_H - 0.6),
            to: Point::new(area.x + area.w, area.y + RULER_H - 0.6),
            stroke: Stroke::new(Color::rgba(0, 0, 0, 140), 1.2),
        },
    ];
    // Ticks menores por beat.
    let first_beat = view.scroll_beats.floor() as i32;
    for i in 0..((area.w / view.px_per_beat).ceil() as i32 + 2) {
        let beat = first_beat + i;
        if beat < 0 {
            continue;
        }
        let x = area.x + view.beat_to_x(beat as f32);
        if x < area.x || x > area.x + area.w {
            continue;
        }
        shapes.push(Shape::Line {
            from: Point::new(x, area.y + RULER_H - 4.0),
            to: Point::new(x, area.y + RULER_H),
            stroke: Stroke::new(theme.tick.with_alpha(90), 0.9),
        });
    }
    let bpb = view.beats_per_bar.max(1) as f32;
    let first_bar = (view.scroll_beats / bpb).floor() as i32;
    let bars = (area.w / (view.px_per_beat * bpb)).ceil() as i32 + 2;
    for i in 0..bars {
        let bar = first_bar + i;
        if bar < 0 {
            continue;
        }
        let x = area.x + view.beat_to_x(bar as f32 * bpb);
        if x < area.x - 1.0 || x > area.x + area.w {
            continue;
        }
        shapes.push(Shape::Line {
            from: Point::new(x, area.y + RULER_H - 7.0),
            to: Point::new(x, area.y + RULER_H),
            stroke: Stroke::new(theme.tick, 1.2),
        });
        shapes.push(Shape::Text {
            pos: Point::new(x + 5.0, area.y + 15.0),
            content: format!("{}", bar + 1),
            size: 11.0,
            color: theme.label,
            anchor: Anchor::Start,
            bold: true,
            letter_spacing: 0.5,
        });
    }
    shapes
}

/// Rejilla vertical de beats/compases dentro del área de edición.
#[must_use]
pub fn beat_grid(theme: &Theme, area: Rect, view: &BeatView) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let bpb = view.beats_per_bar.max(1) as f32;
    let first = view.scroll_beats.floor() as i32;
    let count = (area.w / view.px_per_beat).ceil() as i32 + 2;
    for i in 0..count {
        let beat = first + i;
        if beat < 0 {
            continue;
        }
        let x = area.x + view.beat_to_x(beat as f32);
        if x < area.x || x > area.x + area.w {
            continue;
        }
        let is_bar = (beat as f32 % bpb).abs() < 0.01;
        shapes.push(Shape::Line {
            from: Point::new(x, area.y),
            to: Point::new(x, area.y + area.h),
            stroke: Stroke::new(
                theme.label_dim.with_alpha(if is_bar { 95 } else { 30 }),
                if is_bar { 1.2 } else { 0.8 },
            ),
        });
    }
    shapes
}

/// Línea de playhead con triángulo en la regla.
#[must_use]
pub fn playhead(theme: &Theme, area: Rect, x: f32) -> Vec<Shape> {
    if x < area.x || x > area.x + area.w {
        return Vec::new();
    }
    vec![
        Shape::Line {
            from: Point::new(x, area.y),
            to: Point::new(x, area.y + area.h),
            stroke: Stroke::new(theme.danger.with_alpha(46), 5.0),
        },
        Shape::Line {
            from: Point::new(x, area.y),
            to: Point::new(x, area.y + area.h),
            stroke: Stroke::new(theme.danger, 1.7),
        },
        Shape::Path {
            cmds: vec![
                crate::display::PathCmd::Move(Point::new(x - 6.0, area.y)),
                crate::display::PathCmd::Line(Point::new(x + 6.0, area.y)),
                crate::display::PathCmd::Line(Point::new(x, area.y + 9.0)),
                crate::display::PathCmd::Close,
            ],
            fill: Some(Paint::solid(theme.danger)),
            stroke: Some(Stroke::new(theme.danger.darken(0.45), 0.9)),
        },
    ]
}

/// Etiqueta del editor en la esquina superior izquierda de la celda.
#[must_use]
pub fn editor_label(theme: &Theme, cell: Rect, text: &str) -> Shape {
    Shape::Text {
        pos: Point::new(cell.x + 10.0, cell.y + cell.h - 8.0),
        content: text.to_uppercase(),
        size: 11.0,
        color: theme.label_dim,
        anchor: Anchor::Start,
        bold: true,
        letter_spacing: 2.0,
    }
}
