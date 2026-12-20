//! Dibujo del device browser por estanterías con búsqueda y arrastre.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_editors::{editor_frame, editor_label};
use crate::draw_rack::text;
use crate::editors::EditorDoc;
use crate::theme::Theme;

/// Zona de una tarjeta de estantería en la vista filtrada.
#[must_use]
pub fn shelf_item_zone(cell: Rect, row: usize, col: usize) -> Rect {
    Rect::new(
        cell.x + 16.0 + col as f32 * 148.0,
        cell.y + 64.0 + row as f32 * 104.0,
        138.0,
        76.0,
    )
}

#[must_use]
pub fn draw_device_browser(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut out = editor_frame(theme, cell);
    let Some(EditorDoc::DeviceBrowser(doc)) = &comp.editor else {
        return out;
    };
    // Buscador.
    let search = Rect::new(cell.x + 16.0, cell.y + 14.0, cell.w - 32.0, 30.0);
    out.push(Shape::Rect {
        rect: search,
        radius: 8.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 90))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    out.push(text(
        Point::new(search.x + 12.0, search.y + 20.0),
        if doc.query.is_empty() {
            "Search devices…"
        } else {
            &doc.query
        },
        13.0,
        if doc.query.is_empty() {
            theme.label_dim
        } else {
            theme.label
        },
        Anchor::Start,
    ));
    for (row, (shelf_idx, items)) in doc.visible().iter().enumerate() {
        let shelf = &doc.shelves[*shelf_idx];
        out.push(text(
            Point::new(cell.x + 16.0, cell.y + 58.0 + row as f32 * 104.0),
            &shelf.name.to_uppercase(),
            10.5,
            theme.label_dim,
            Anchor::Start,
        ));
        for (col, &item_idx) in items.iter().enumerate() {
            let item = &shelf.items[item_idx];
            let zone = shelf_item_zone(cell, row, col);
            if zone.x + zone.w > cell.x + cell.w - 8.0 {
                break;
            }
            let selected = doc.selected == Some((*shelf_idx, item_idx));
            out.push(Shape::Rect {
                rect: zone,
                radius: 8.0,
                fill: Some(Paint::solid(item.color.with_alpha(30))),
                stroke: Some(Stroke::new(
                    if selected {
                        theme.accent
                    } else {
                        item.color.with_alpha(150)
                    },
                    if selected { 2.0 } else { 1.0 },
                )),
            });
            out.push(text(
                Point::new(zone.x + 10.0, zone.y + 24.0),
                &item.name,
                13.0,
                theme.label,
                Anchor::Start,
            ));
            out.push(text(
                Point::new(zone.x + 10.0, zone.y + 42.0),
                &item.kind,
                9.5,
                item.color,
                Anchor::Start,
            ));
            if item.favorite {
                out.push(text(
                    Point::new(zone.x + zone.w - 10.0, zone.y + 20.0),
                    "★",
                    13.0,
                    Color::rgb(255, 196, 64),
                    Anchor::End,
                ));
            }
        }
    }
    if doc.dragging {
        if let Some((s, i)) = doc.drag_item {
            if let Some(item) = doc.shelves.get(s).and_then(|sh| sh.items.get(i)) {
                let ghost = Rect::new(doc.drag_pos.0 - 60.0, doc.drag_pos.1 - 18.0, 120.0, 36.0);
                out.push(Shape::Rect {
                    rect: ghost,
                    radius: 6.0,
                    fill: Some(Paint::solid(item.color.with_alpha(120))),
                    stroke: Some(Stroke::new(item.color, 1.4)),
                });
                out.push(text(
                    Point::new(ghost.center().x, ghost.center().y + 4.0),
                    &item.name,
                    12.0,
                    theme.label,
                    Anchor::Middle,
                ));
            }
        }
    }
    out.push(editor_label(theme, cell, &comp.label));
    out
}
