//! Dibujo de la lane de automatización: rejilla de compases, curva con
//! relleno, breakpoints, tiradores de curva, playhead y tooltip.

use crate::app_automation::AutomationLaneDoc;
use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{plate, surface, text};
use crate::editors::EditorDoc;
use crate::theme::Theme;

/// Área de edición dentro de la celda (dibujo y gesto comparten).
#[must_use]
pub fn automation_area(cell: Rect) -> Rect {
    Rect::new(cell.x + 44.0, cell.y + 40.0, cell.w - 62.0, cell.h - 66.0)
}

/// Beat/valor → punto en el área.
#[must_use]
pub fn automation_xy(area: Rect, doc: &AutomationLaneDoc, beat: f32, value: f32) -> Point {
    Point::new(
        area.x + area.w * (beat / doc.len_beats).clamp(0.0, 1.0),
        area.y + area.h * (1.0 - value.clamp(0.0, 1.0)),
    )
}

/// Punto → (beat, valor).
#[must_use]
pub fn automation_at(area: Rect, doc: &AutomationLaneDoc, x: f32, y: f32) -> (f32, f32) {
    (
        ((x - area.x) / area.w).clamp(0.0, 1.0) * doc.len_beats,
        (1.0 - (y - area.y) / area.h).clamp(0.0, 1.0),
    )
}

/// Tirador de curva: punto medio del segmento desplazado por la curva.
#[must_use]
pub fn curve_handle(area: Rect, doc: &AutomationLaneDoc, idx: usize) -> Option<Point> {
    let a = doc.points.get(idx)?;
    let b = doc.points.get(idx + 1)?;
    let mid_beat = (a.beat + b.beat) / 2.0;
    Some(automation_xy(area, doc, mid_beat, doc.value_at(mid_beat)))
}

/// Dibuja la lane completa.
#[must_use]
pub fn draw_automation_lane(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = AutomationLaneDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::AutomationLane(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "AUTOMATION", &mut out);
    out.push(text(
        Point::new(cell.x + cell.w - 14.0, cell.y + 22.0),
        &doc.param,
        11.0,
        theme.accent,
        Anchor::End,
        true,
    ));
    let area = automation_area(cell);
    out.push(Shape::Rect {
        rect: area,
        radius: 7.0,
        fill: Some(Paint::solid(surface(theme))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    // Rejilla: compases verticales, cuartos horizontales.
    let bars = (doc.len_beats / 4.0).ceil() as i32;
    for bar in 0..=bars {
        let x = area.x + area.w * (bar as f32 * 4.0 / doc.len_beats).min(1.0);
        out.push(Shape::Line {
            from: Point::new(x, area.y),
            to: Point::new(x, area.y + area.h),
            stroke: Stroke::new(theme.label_dim.with_alpha(70), 1.0),
        });
        out.push(text(
            Point::new(x + 4.0, area.y + area.h + 17.0),
            &format!("{}", bar + 1),
            9.5,
            theme.label_dim,
            Anchor::Start,
            false,
        ));
    }
    for i in 0..=4 {
        let y = area.y + area.h * i as f32 / 4.0;
        out.push(Shape::Line {
            from: Point::new(area.x, y),
            to: Point::new(area.x + area.w, y),
            stroke: Stroke::new(theme.label_dim.with_alpha(45), 1.0),
        });
    }
    // Curva muestreada + relleno bajo ella.
    if !doc.points.is_empty() {
        let steps = 96;
        let mut cmds = Vec::new();
        for i in 0..=steps {
            let beat = doc.len_beats * i as f32 / steps as f32;
            let p = automation_xy(area, doc, beat, doc.value_at(beat));
            cmds.push(if i == 0 {
                PathCmd::Move(p)
            } else {
                PathCmd::Line(p)
            });
        }
        let mut fill_cmds = cmds.clone();
        fill_cmds.push(PathCmd::Line(Point::new(area.x + area.w, area.y + area.h)));
        fill_cmds.push(PathCmd::Line(Point::new(area.x, area.y + area.h)));
        fill_cmds.push(PathCmd::Close);
        out.push(Shape::Path {
            cmds: fill_cmds,
            fill: Some(Paint::solid(theme.accent.with_alpha(52))),
            stroke: None,
        });
        out.push(Shape::Path {
            cmds,
            fill: None,
            stroke: Some(Stroke::new(theme.accent, 2.4)),
        });
    }
    // Tiradores de curva (rombos) y breakpoints.
    for i in 0..doc.points.len().saturating_sub(1) {
        if let Some(p) = curve_handle(area, doc, i) {
            out.push(Shape::Path {
                cmds: vec![
                    PathCmd::Move(Point::new(p.x, p.y - 5.0)),
                    PathCmd::Line(Point::new(p.x + 5.0, p.y)),
                    PathCmd::Line(Point::new(p.x, p.y + 5.0)),
                    PathCmd::Line(Point::new(p.x - 5.0, p.y)),
                    PathCmd::Close,
                ],
                fill: Some(Paint::solid(surface(theme))),
                stroke: Some(Stroke::new(theme.accent, 1.4)),
            });
        }
    }
    for (i, point) in doc.points.iter().enumerate() {
        let p = automation_xy(area, doc, point.beat, point.value);
        let selected = doc.selected == Some(i);
        out.push(Shape::Circle {
            center: p,
            radius: if selected { 7.0 } else { 5.5 },
            fill: Some(Paint::solid(if selected {
                Color::rgb(255, 255, 255)
            } else {
                theme.accent
            })),
            stroke: Some(Stroke::new(theme.accent.darken(0.45), 1.6)),
        });
    }
    if doc.playhead_beat >= 0.0 {
        let p = automation_xy(area, doc, doc.playhead_beat, 0.0);
        out.push(Shape::Line {
            from: Point::new(p.x, area.y),
            to: Point::new(p.x, area.y + area.h),
            stroke: Stroke::new(theme.danger, 1.8),
        });
    }
    // Tooltip con el valor bajo el puntero.
    if let Some((beat, value)) = doc.hover {
        let p = automation_xy(area, doc, beat, doc.value_at(beat));
        let label = format!("{:.2}", doc.value_at(beat));
        let _ = value;
        let tip = Rect::new(
            (p.x - 28.0).clamp(area.x, area.x + area.w - 56.0),
            (p.y - 34.0).max(area.y + 4.0),
            56.0,
            22.0,
        );
        out.push(Shape::Rect {
            rect: tip,
            radius: 5.0,
            fill: Some(Paint::solid(theme.panel_edge.with_alpha(235))),
            stroke: Some(Stroke::new(theme.accent, 1.0)),
        });
        out.push(text(
            Point::new(tip.center().x, tip.center().y + 4.0),
            &label,
            11.0,
            Color::rgb(255, 255, 255),
            Anchor::Middle,
            true,
        ));
        out.push(Shape::Circle {
            center: p,
            radius: 4.0,
            fill: Some(Paint::solid(Color::rgb(255, 255, 255))),
            stroke: Some(Stroke::new(theme.accent, 1.6)),
        });
    }
    out
}
