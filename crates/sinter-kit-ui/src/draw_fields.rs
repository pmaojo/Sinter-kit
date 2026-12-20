//! Dibujo de campos: superficie hundida con borde de pelo, nombre a
//! la izquierda en gris impreso, valor a la derecha; el acento del
//! tema marca relleno, elegido y foco de edición. Sin assets.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{raised, surface, text};
use crate::editors::EditorDoc;
use crate::fields::{FieldDoc, FieldKind};
use crate::theme::Theme;

/// Rect del campo dentro de su celda (compartido con el gesto).
#[must_use]
pub fn field_rect(cell: Rect) -> Rect {
    Rect::new(cell.x + 8.0, cell.y + 8.0, cell.w - 16.0, 44.0)
}

/// Rect de una fila del menú de select abierto.
#[must_use]
pub fn select_row_rect(cell: Rect, row: usize) -> Rect {
    let f = field_rect(cell);
    Rect::new(f.x, f.y + f.h + 6.0 + row as f32 * 30.0, f.w, 30.0)
}

fn field_shape(theme: &Theme, rect: Rect, doc: &FieldDoc, out: &mut Vec<Shape>) {
    let radius = (theme.corner_radius * 0.7).clamp(4.0, 12.0);
    out.push(Shape::Rect {
        rect,
        radius,
        fill: Some(Paint::solid(surface(theme))),
        stroke: Some(Stroke::new(
            if doc.editing.is_some() || doc.open {
                theme.accent
            } else {
                theme.panel_edge
            },
            1.2,
        )),
    });
    // Luz cenital: filo claro arriba, sombra de contacto abajo.
    out.push(Shape::Line {
        from: Point::new(rect.x + radius, rect.y + 1.2),
        to: Point::new(rect.x + rect.w - radius, rect.y + 1.2),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 46), 1.0),
    });
}

/// Dibuja cualquier variante de campo y el Value Display.
#[must_use]
pub fn draw_field(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = FieldDoc::new(FieldKind::Parameter);
    let doc = match &comp.editor {
        Some(EditorDoc::Field(d)) => d,
        _ => &fallback,
    };
    let rect = field_rect(cell);
    let mut out = Vec::new();
    // Relleno del slider/range bajo el texto, en acento atenuado.
    field_shape(theme, rect, doc, &mut out);
    match doc.kind {
        FieldKind::Slider => fill_bar(theme, rect, 0.0, doc.norm(), &mut out),
        FieldKind::Range => {
            let span = (doc.max - doc.min).abs().max(f64::EPSILON);
            let lo = ((doc.lo - doc.min) / span).clamp(0.0, 1.0) as f32;
            let hi = ((doc.hi - doc.min) / span).clamp(0.0, 1.0) as f32;
            fill_bar(theme, rect, lo, hi, &mut out);
            for t in [lo, hi] {
                handle(theme, rect, t, &mut out);
            }
        }
        _ => {}
    }
    // Nombre impreso a la izquierda.
    out.push(text(
        Point::new(rect.x + 14.0, rect.center().y + 4.0),
        &comp.label,
        11.0,
        theme.label_dim,
        Anchor::Start,
        true,
    ));
    match doc.kind {
        FieldKind::Choice => choice_row(theme, rect, doc, &mut out),
        FieldKind::Action if doc.options.len() > 1 => action_row(theme, rect, doc, &mut out),
        FieldKind::Switch => switch_pill(theme, rect, doc, &mut out),
        FieldKind::Color => color_value(theme, rect, doc, &mut out),
        FieldKind::Select => {
            value_text(theme, rect, doc, &mut out);
            out.push(text(
                Point::new(rect.x + rect.w - 14.0, rect.center().y + 5.0),
                if doc.open { "▴" } else { "▾" },
                13.0,
                theme.label_dim,
                Anchor::End,
                false,
            ));
            if doc.open {
                select_menu(theme, cell, doc, &mut out);
            }
        }
        FieldKind::Action => {
            // Campo-botón único: centrado y con acento.
            out.push(text(
                Point::new(rect.center().x, rect.center().y + 5.0),
                &doc.display_text(),
                13.0,
                theme.label_accent,
                Anchor::Middle,
                true,
            ));
        }
        FieldKind::Text if doc.multiline => {
            for (i, line) in doc.display_text().lines().take(3).enumerate() {
                out.push(text(
                    Point::new(rect.x + rect.w - 14.0, rect.y + 18.0 + i as f32 * 15.0),
                    line,
                    12.0,
                    theme.label,
                    Anchor::End,
                    false,
                ));
            }
        }
        _ => value_text(theme, rect, doc, &mut out),
    }
    out
}

fn fill_bar(theme: &Theme, rect: Rect, from: f32, to: f32, out: &mut Vec<Shape>) {
    let w = rect.w * (to - from).clamp(0.0, 1.0);
    if w > 1.0 {
        out.push(Shape::Rect {
            rect: Rect::new(rect.x + rect.w * from, rect.y + 2.0, w, rect.h - 4.0),
            radius: 6.0,
            fill: Some(Paint::solid(theme.accent.with_alpha(64))),
            stroke: None,
        });
    }
}

fn handle(theme: &Theme, rect: Rect, t: f32, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect: Rect::new(rect.x + rect.w * t - 3.0, rect.y + 6.0, 6.0, rect.h - 12.0),
        radius: 3.0,
        fill: Some(Paint::solid(theme.accent)),
        stroke: None,
    });
}

fn value_text(theme: &Theme, rect: Rect, doc: &FieldDoc, out: &mut Vec<Shape>) {
    let pad = if doc.kind == FieldKind::Select {
        30.0
    } else {
        14.0
    };
    out.push(text(
        Point::new(rect.x + rect.w - pad, rect.center().y + 5.0),
        &doc.display_text(),
        14.0,
        theme.label,
        Anchor::End,
        doc.kind == FieldKind::ValueDisplay,
    ));
}

fn segments(
    theme: &Theme,
    rect: Rect,
    labels: &[String],
    chosen: Option<usize>,
    out: &mut Vec<Shape>,
) {
    if labels.is_empty() {
        return;
    }
    let area = Rect::new(
        rect.x + rect.w / 2.0,
        rect.y + 6.0,
        rect.w / 2.0 - 8.0,
        rect.h - 12.0,
    );
    let w = area.w / labels.len() as f32;
    for (i, label) in labels.iter().enumerate() {
        let seg = Rect::new(area.x + i as f32 * w + 2.0, area.y, w - 4.0, area.h);
        let lit = chosen == Some(i);
        out.push(Shape::Rect {
            rect: seg,
            radius: 6.0,
            fill: Some(Paint::solid(if lit {
                theme.accent.darken(0.15)
            } else {
                raised(theme)
            })),
            stroke: Some(Stroke::new(theme.panel_edge, 0.8)),
        });
        out.push(text(
            Point::new(seg.center().x, seg.center().y + 4.0),
            label,
            11.0,
            if lit {
                Color::rgb(255, 255, 255)
            } else {
                theme.label
            },
            Anchor::Middle,
            lit,
        ));
    }
}

fn choice_row(theme: &Theme, rect: Rect, doc: &FieldDoc, out: &mut Vec<Shape>) {
    segments(theme, rect, &doc.options, Some(doc.selected), out);
}

fn action_row(theme: &Theme, rect: Rect, doc: &FieldDoc, out: &mut Vec<Shape>) {
    segments(theme, rect, &doc.options, None, out);
}

fn switch_pill(theme: &Theme, rect: Rect, doc: &FieldDoc, out: &mut Vec<Shape>) {
    let pill = Rect::new(rect.x + rect.w - 58.0, rect.center().y - 11.0, 44.0, 22.0);
    out.push(Shape::Rect {
        rect: pill,
        radius: 11.0,
        fill: Some(Paint::solid(if doc.on {
            theme.accent
        } else {
            raised(theme)
        })),
        stroke: Some(Stroke::new(theme.panel_edge, 0.8)),
    });
    let cx = if doc.on {
        pill.x + pill.w - 11.0
    } else {
        pill.x + 11.0
    };
    out.push(Shape::Circle {
        center: Point::new(cx, pill.center().y),
        radius: 8.0,
        fill: Some(Paint::solid(Color::rgb(244, 244, 245))),
        stroke: None,
    });
}

fn color_value(theme: &Theme, rect: Rect, doc: &FieldDoc, out: &mut Vec<Shape>) {
    out.push(text(
        Point::new(rect.x + rect.w - 52.0, rect.center().y + 5.0),
        &doc.display_text(),
        13.0,
        theme.label,
        Anchor::End,
        false,
    ));
    let swatch = Rect::new(rect.x + rect.w - 42.0, rect.center().y - 11.0, 28.0, 22.0);
    out.push(Shape::Rect {
        rect: swatch,
        radius: 6.0,
        fill: Some(Paint::solid(doc.color)),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
}

fn select_menu(theme: &Theme, cell: Rect, doc: &FieldDoc, out: &mut Vec<Shape>) {
    for (i, option) in doc.options.iter().enumerate() {
        let row = select_row_rect(cell, i);
        let lit = i == doc.highlighted;
        out.push(Shape::Rect {
            rect: row,
            radius: 6.0,
            fill: Some(Paint::solid(if lit {
                theme.accent.with_alpha(90)
            } else {
                raised(theme)
            })),
            stroke: Some(Stroke::new(theme.panel_edge, 0.8)),
        });
        out.push(text(
            Point::new(row.x + 14.0, row.center().y + 4.0),
            option,
            12.0,
            theme.label,
            Anchor::Start,
            i == doc.selected,
        ));
        if i == doc.selected {
            out.push(text(
                Point::new(row.x + row.w - 14.0, row.center().y + 4.0),
                "✓",
                12.0,
                theme.label_accent,
                Anchor::End,
                true,
            ));
        }
    }
}
