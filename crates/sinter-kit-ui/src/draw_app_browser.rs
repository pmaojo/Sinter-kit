//! Dibujo de navegador (árbol + búsqueda) y lista de presets
//! (categorías, favorito, prev/next). Geometría compartida con el gesto.

use crate::app_browser::{BrowserDoc, PresetListDoc};
use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{plate, scrollbar, small_button, surface, text, truncate};
use crate::editors::EditorDoc;
use crate::theme::Theme;

pub const ROW_H: f32 = 27.0;

/// Caja de búsqueda del navegador.
#[must_use]
pub fn browser_search_rect(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 34.0, cell.w - 28.0, 32.0)
}
/// Área de filas del navegador.
#[must_use]
pub fn browser_list_area(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 74.0, cell.w - 28.0, cell.h - 88.0)
}
/// Filas que caben en un área.
#[must_use]
pub fn visible_rows(area: Rect) -> usize {
    (area.h / ROW_H).floor().max(1.0) as usize
}
/// Rect de la fila visible `row` en un área de lista.
#[must_use]
pub fn list_row_rect(area: Rect, row: usize) -> Rect {
    Rect::new(area.x, area.y + row as f32 * ROW_H, area.w, ROW_H)
}

fn search_box(theme: &Theme, rect: Rect, query: &str, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect,
        radius: 7.0,
        fill: Some(Paint::solid(surface(theme))),
        stroke: Some(Stroke::new(theme.accent.with_alpha(170), 1.2)),
    });
    out.push(text(
        Point::new(rect.x + 12.0, rect.center().y + 5.0),
        "⌕",
        16.0,
        theme.label_dim,
        Anchor::Start,
        true,
    ));
    let (content, color) = if query.is_empty() {
        ("Search…".to_string(), theme.label_dim)
    } else {
        (format!("{query}▏"), theme.label)
    };
    out.push(text(
        Point::new(rect.x + 36.0, rect.center().y + 5.0),
        &content,
        12.5,
        color,
        Anchor::Start,
        false,
    ));
}

/// Dibuja el navegador completo.
#[must_use]
pub fn draw_browser(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = BrowserDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::Browser(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "BROWSER", &mut out);
    search_box(theme, browser_search_rect(cell), &doc.query, &mut out);
    let area = browser_list_area(cell);
    out.push(Shape::Rect {
        rect: area,
        radius: 7.0,
        fill: Some(Paint::solid(surface(theme))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    let vis = doc.visible_indices();
    let rows = visible_rows(area);
    for (row, &idx) in vis.iter().skip(doc.scroll).take(rows).enumerate() {
        let node = &doc.nodes[idx];
        let rect = list_row_rect(area, row);
        if doc.selected == Some(idx) {
            out.push(Shape::Rect {
                rect: rect.inset(2.0),
                radius: 5.0,
                fill: Some(Paint::solid(theme.accent.with_alpha(90))),
                stroke: Some(Stroke::new(theme.accent, 1.0)),
            });
        }
        let x = rect.x + 12.0 + f32::from(node.depth) * 20.0;
        let glyph = if node.is_folder() {
            if node.expanded {
                "▾"
            } else {
                "▸"
            }
        } else {
            node.kind.glyph()
        };
        out.push(text(
            Point::new(x, rect.center().y + 5.0),
            glyph,
            12.0,
            if node.is_folder() {
                theme.accent
            } else {
                theme.label_dim
            },
            Anchor::Start,
            true,
        ));
        out.push(text(
            Point::new(x + 20.0, rect.center().y + 5.0),
            &truncate(&node.name, 24),
            12.5,
            theme.label,
            Anchor::Start,
            node.is_folder(),
        ));
    }
    if vis.is_empty() {
        out.push(text(
            Point::new(area.center().x, area.center().y),
            "No results",
            12.0,
            theme.label_dim,
            Anchor::Middle,
            false,
        ));
    }
    scrollbar(theme, area, vis.len(), rows, doc.scroll, &mut out);
    // Fantasma de arrastre siguiendo al puntero.
    if doc.dragging {
        if let Some(idx) = doc.drag_node {
            let (x, y) = doc.drag_pos;
            let ghost = Rect::new(x + 12.0, y - 14.0, 170.0, 28.0);
            out.push(Shape::Rect {
                rect: ghost,
                radius: 6.0,
                fill: Some(Paint::solid(theme.accent.with_alpha(215))),
                stroke: Some(Stroke::new(Color::rgb(255, 255, 255), 1.0)),
            });
            out.push(text(
                Point::new(ghost.x + 12.0, ghost.center().y + 5.0),
                &truncate(&doc.nodes[idx].name, 20),
                12.0,
                Color::rgb(255, 255, 255),
                Anchor::Start,
                true,
            ));
        }
    }
    out
}

/// Chips de categoría: `All` + categorías, con sus rects.
#[must_use]
pub fn preset_category_rects(cell: Rect, doc: &PresetListDoc) -> Vec<(Option<String>, Rect)> {
    let mut out = Vec::new();
    let mut x = cell.x + 14.0;
    let mut labels: Vec<Option<String>> = vec![None];
    labels.extend(doc.categories().into_iter().map(Some));
    for label in labels {
        let name = label.as_deref().unwrap_or("All");
        let w = 18.0 + name.len() as f32 * 5.4;
        if x + w > cell.x + cell.w - 14.0 {
            break;
        }
        out.push((label, Rect::new(x, cell.y + 34.0, w, 26.0)));
        x += w + 6.0;
    }
    out
}
/// Botones prev/next de presets.
#[must_use]
pub fn preset_step_rects(cell: Rect) -> (Rect, Rect) {
    (
        Rect::new(cell.x + cell.w - 72.0, cell.y + 8.0, 28.0, 24.0),
        Rect::new(cell.x + cell.w - 40.0, cell.y + 8.0, 28.0, 24.0),
    )
}
/// Área de filas de presets.
#[must_use]
pub fn preset_list_area(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 68.0, cell.w - 28.0, cell.h - 82.0)
}

/// Dibuja la lista de presets.
#[must_use]
pub fn draw_preset_list(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = PresetListDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::PresetList(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "PRESETS", &mut out);
    for (cat, rect) in preset_category_rects(cell, doc) {
        let active = doc.category == cat;
        small_button(
            theme,
            rect,
            cat.as_deref().unwrap_or("All"),
            active.then_some(theme.accent),
            &mut out,
        );
    }
    let (prev, next) = preset_step_rects(cell);
    small_button(theme, prev, "‹", None, &mut out);
    small_button(theme, next, "›", None, &mut out);
    let area = preset_list_area(cell);
    out.push(Shape::Rect {
        rect: area,
        radius: 7.0,
        fill: Some(Paint::solid(surface(theme))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    let vis = doc.visible_indices();
    let rows = visible_rows(area);
    for (row, &idx) in vis.iter().skip(doc.scroll).take(rows).enumerate() {
        let preset = &doc.presets[idx];
        let rect = list_row_rect(area, row);
        if doc.selected == Some(idx) {
            out.push(Shape::Rect {
                rect: rect.inset(2.0),
                radius: 5.0,
                fill: Some(Paint::solid(theme.accent.with_alpha(90))),
                stroke: Some(Stroke::new(theme.accent, 1.0)),
            });
        }
        out.push(text(
            Point::new(rect.x + 12.0, rect.center().y + 5.0),
            &truncate(&preset.name, 22),
            12.5,
            theme.label,
            Anchor::Start,
            doc.selected == Some(idx),
        ));
        out.push(text(
            Point::new(rect.x + rect.w - 44.0, rect.center().y + 4.0),
            &truncate(&preset.category, 8),
            10.0,
            theme.label_dim,
            Anchor::End,
            false,
        ));
        out.push(text(
            Point::new(rect.x + rect.w - 24.0, rect.center().y + 6.0),
            if preset.favorite { "★" } else { "☆" },
            15.0,
            if preset.favorite {
                Color::rgb(246, 196, 36)
            } else {
                theme.label_dim.with_alpha(140)
            },
            Anchor::Middle,
            true,
        ));
    }
    scrollbar(theme, area, vis.len(), rows, doc.scroll, &mut out);
    out
}
