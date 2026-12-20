//! Dibujo de menú contextual, diálogo modal, dropdown y campo
//! numérico. Geometría compartida con el gesto.

use crate::app_controls::{ContextMenuDoc, DropdownDoc};
use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{plate, raised, small_button, surface, text, truncate};
use crate::editors::EditorDoc;
use crate::theme::Theme;

pub const MENU_ROW_H: f32 = 27.0;

/// Botón disparador y lista flotante del menú contextual.
#[must_use]
pub fn menu_trigger_rect(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 34.0, 150.0, 32.0)
}
#[must_use]
pub fn menu_list_rect(cell: Rect, items: usize) -> Rect {
    Rect::new(
        cell.x + 14.0,
        cell.y + 72.0,
        cell.w - 28.0,
        items as f32 * MENU_ROW_H + 10.0,
    )
}

fn floating_plate(theme: &Theme, rect: Rect, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect: Rect::new(rect.x + 3.0, rect.y + 5.0, rect.w, rect.h),
        radius: 9.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 110))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect,
        radius: 9.0,
        fill: Some(Paint::solid(raised(theme))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
}

/// Dibuja el menú contextual.
#[must_use]
pub fn draw_context_menu(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = ContextMenuDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::ContextMenu(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "CONTEXT MENU", &mut out);
    small_button(
        theme,
        menu_trigger_rect(cell),
        "Track ▾",
        doc.open.then_some(theme.accent),
        &mut out,
    );
    if let Some(action) = &doc.last_action {
        out.push(text(
            Point::new(cell.x + cell.w - 14.0, cell.y + 55.0),
            &truncate(action, 18),
            11.0,
            theme.accent,
            Anchor::End,
            true,
        ));
    }
    if !doc.open {
        return out;
    }
    let list = menu_list_rect(cell, doc.items.len());
    floating_plate(theme, list, &mut out);
    for (i, item) in doc.items.iter().enumerate() {
        let rect = Rect::new(
            list.x + 5.0,
            list.y + 5.0 + i as f32 * MENU_ROW_H,
            list.w - 10.0,
            MENU_ROW_H,
        );
        if item.separator {
            out.push(Shape::Line {
                from: Point::new(rect.x + 8.0, rect.center().y),
                to: Point::new(rect.x + rect.w - 8.0, rect.center().y),
                stroke: Stroke::new(theme.label_dim.with_alpha(90), 1.0),
            });
            continue;
        }
        if doc.highlighted == Some(i) {
            out.push(Shape::Rect {
                rect,
                radius: 5.0,
                fill: Some(Paint::solid(theme.accent)),
                stroke: None,
            });
        }
        let color = if !item.enabled {
            theme.label_dim.with_alpha(110)
        } else if doc.highlighted == Some(i) {
            Color::rgb(255, 255, 255)
        } else {
            theme.label
        };
        if item.checked {
            out.push(text(
                Point::new(rect.x + 10.0, rect.center().y + 5.0),
                "✓",
                12.0,
                color,
                Anchor::Start,
                true,
            ));
        }
        out.push(text(
            Point::new(rect.x + 30.0, rect.center().y + 5.0),
            &item.label,
            12.5,
            color,
            Anchor::Start,
            false,
        ));
        if !item.shortcut.is_empty() {
            out.push(text(
                Point::new(rect.x + rect.w - 12.0, rect.center().y + 5.0),
                &item.shortcut,
                11.0,
                color.with_alpha(170),
                Anchor::End,
                false,
            ));
        }
    }
    out
}

/// Campo del dropdown.
#[must_use]
pub fn dropdown_field_rect(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 34.0, cell.w - 28.0, 36.0)
}
/// Lista desplegada del dropdown.
#[must_use]
pub fn dropdown_list_rect(cell: Rect, options: usize) -> Rect {
    Rect::new(
        cell.x + 14.0,
        cell.y + 76.0,
        cell.w - 28.0,
        options as f32 * MENU_ROW_H + 10.0,
    )
}

/// Dibuja el dropdown.
#[must_use]
pub fn draw_dropdown(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = DropdownDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::Dropdown(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "DROPDOWN", &mut out);
    let field = dropdown_field_rect(cell);
    out.push(Shape::Rect {
        rect: field,
        radius: 7.0,
        fill: Some(Paint::solid(surface(theme))),
        stroke: Some(Stroke::new(
            if doc.open {
                theme.accent
            } else {
                theme.panel_edge
            },
            1.4,
        )),
    });
    out.push(text(
        Point::new(field.x + 14.0, field.center().y + 5.0),
        doc.options.get(doc.selected).map_or("", String::as_str),
        13.0,
        theme.label,
        Anchor::Start,
        true,
    ));
    out.push(text(
        Point::new(field.x + field.w - 16.0, field.center().y + 5.0),
        if doc.open { "▴" } else { "▾" },
        14.0,
        theme.label_dim,
        Anchor::Middle,
        true,
    ));
    if doc.open {
        let list = dropdown_list_rect(cell, doc.options.len());
        floating_plate(theme, list, &mut out);
        for (i, option) in doc.options.iter().enumerate() {
            let rect = Rect::new(
                list.x + 5.0,
                list.y + 5.0 + i as f32 * MENU_ROW_H,
                list.w - 10.0,
                MENU_ROW_H,
            );
            if doc.highlighted == i {
                out.push(Shape::Rect {
                    rect,
                    radius: 5.0,
                    fill: Some(Paint::solid(theme.accent.with_alpha(110))),
                    stroke: None,
                });
            }
            out.push(text(
                Point::new(rect.x + 12.0, rect.center().y + 5.0),
                option,
                12.5,
                theme.label,
                Anchor::Start,
                doc.selected == i,
            ));
            if doc.selected == i {
                out.push(text(
                    Point::new(rect.x + rect.w - 12.0, rect.center().y + 5.0),
                    "✓",
                    12.0,
                    theme.accent,
                    Anchor::End,
                    true,
                ));
            }
        }
    }
    out
}
