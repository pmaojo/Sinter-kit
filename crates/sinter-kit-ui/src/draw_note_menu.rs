//! Dibujo de los menús de notas: escala, edición y búsqueda.

use crate::app_controls::MenuItem;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_editors::{editor_frame, editor_label};
use crate::draw_workstation::text;
use crate::editors::EditorDoc;
use crate::theme::Theme;

/// Alto de fila de menú (dibujo y gesto comparten).
pub const MENU_ROW_H: f32 = 24.0;

/// Filas de un menú de notas dentro de la celda.
#[must_use]
pub fn menu_rows_area(cell: Rect) -> Rect {
    Rect::new(cell.x + 8.0, cell.y + 30.0, cell.w - 16.0, cell.h - 38.0)
}

fn draw_menu(
    theme: &Theme,
    cell: Rect,
    comp: &Component,
    items: &[MenuItem],
    highlighted: usize,
    footer: Option<String>,
) -> Vec<Shape> {
    let mut out = editor_frame(theme, cell);
    let area = menu_rows_area(cell);
    for (i, item) in items.iter().enumerate() {
        let y = area.y + i as f32 * MENU_ROW_H;
        if y + MENU_ROW_H > area.y + area.h {
            break;
        }
        if item.separator {
            out.push(Shape::Line {
                from: Point::new(area.x + 6.0, y + MENU_ROW_H / 2.0),
                to: Point::new(area.x + area.w - 6.0, y + MENU_ROW_H / 2.0),
                stroke: Stroke::new(theme.panel_edge, 1.0),
            });
            continue;
        }
        if i == highlighted {
            out.push(Shape::Rect {
                rect: Rect::new(area.x, y + 1.0, area.w, MENU_ROW_H - 2.0),
                radius: 5.0,
                fill: Some(Paint::solid(theme.accent.with_alpha(64))),
                stroke: Some(Stroke::new(theme.accent.with_alpha(160), 1.0)),
            });
        }
        if item.checked {
            out.push(text(
                Point::new(area.x + 8.0, y + 16.0),
                "✓",
                12.0,
                theme.accent,
                Anchor::Start,
            ));
        }
        out.push(text(
            Point::new(area.x + 26.0, y + 16.0),
            &item.label,
            12.5,
            if item.enabled {
                theme.label
            } else {
                theme.label_dim
            },
            Anchor::Start,
        ));
        if !item.shortcut.is_empty() {
            out.push(text(
                Point::new(area.x + area.w - 8.0, y + 16.0),
                &item.shortcut,
                11.0,
                theme.label_dim,
                Anchor::End,
            ));
        }
    }
    if let Some(footer) = footer {
        out.push(text(
            Point::new(cell.x + 14.0, cell.y + cell.h - 10.0),
            &footer,
            11.0,
            theme.label_dim,
            Anchor::Start,
        ));
    }
    out.push(editor_label(theme, cell, &comp.label));
    out
}

#[must_use]
pub fn draw_scale_menu(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    match &comp.editor {
        Some(EditorDoc::ScaleMenu(doc)) => {
            draw_menu(theme, cell, comp, &doc.items(), doc.highlighted, None)
        }
        _ => editor_frame(theme, cell),
    }
}

#[must_use]
pub fn draw_note_edit_menu(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    match &comp.editor {
        Some(EditorDoc::NoteEditMenu(doc)) => draw_menu(
            theme,
            cell,
            comp,
            &doc.items(),
            doc.highlighted,
            doc.last_op.clone(),
        ),
        _ => editor_frame(theme, cell),
    }
}

#[must_use]
pub fn draw_note_find(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    match &comp.editor {
        Some(EditorDoc::NoteFind(doc)) => draw_menu(
            theme,
            cell,
            comp,
            &doc.items(),
            doc.mode as usize,
            Some(format!("{} found", doc.results.len())),
        ),
        _ => editor_frame(theme, cell),
    }
}
