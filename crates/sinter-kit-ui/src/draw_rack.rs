//! Dibujo de rack (macros + cadenas paralelas), device browser por
//! estanterías y mesa completa (canales/retornos/master). Tokens del
//! tema; la geometría de zonas se comparte con el gesto.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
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

pub(crate) fn chip(rect: Rect, label: &str, active: bool, theme: &Theme, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect,
        radius: 4.0,
        fill: Some(Paint::solid(if active {
            theme.accent.with_alpha(80)
        } else {
            Color::rgba(0, 0, 0, 70)
        })),
        stroke: Some(Stroke::new(theme.panel_edge, 0.8)),
    });
    out.push(text(
        Point::new(rect.center().x, rect.center().y + 4.0),
        label,
        10.0,
        if active { theme.label } else { theme.label_dim },
        Anchor::Middle,
    ));
}

/// Zona de un macro del rack (columna izquierda, 2×4).
#[must_use]
pub fn macro_zone(cell: Rect, idx: usize) -> Rect {
    let col = (idx % 2) as f32;
    let row = (idx / 2) as f32;
    Rect::new(
        cell.x + 16.0 + col * 92.0,
        cell.y + 36.0 + row * 78.0,
        84.0,
        72.0,
    )
}

/// Zona de una cadena paralela (fila a la derecha de los macros).
#[must_use]
pub fn chain_zone(cell: Rect, idx: usize, chains: usize) -> Rect {
    let x = cell.x + 212.0;
    let top = cell.y + 36.0;
    let h = (cell.h - 52.0) / chains.max(1) as f32;
    Rect::new(x, top + idx as f32 * h, cell.w - 228.0, h - 8.0)
}

#[must_use]
pub fn draw_rack(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut out = editor_frame(theme, cell);
    let Some(EditorDoc::Rack(doc)) = &comp.editor else {
        return out;
    };
    for (i, m) in doc.macros.iter().enumerate() {
        let zone = macro_zone(cell, i);
        let c = Point::new(zone.center().x, zone.y + 26.0);
        let r = 20.0;
        out.push(Shape::Circle {
            center: c,
            radius: r,
            fill: Some(Paint::lit(
                c,
                r,
                theme.light.direction(),
                theme.panel_top.lighten(0.18),
                theme.panel_bottom.darken(0.2),
            )),
            stroke: Some(Stroke::new(
                if doc.selected_macro == i {
                    theme.accent
                } else {
                    theme.panel_edge
                },
                if doc.selected_macro == i { 2.0 } else { 1.0 },
            )),
        });
        let angle = -135.0 + m.value.clamp(0.0, 1.0) * 270.0;
        out.push(Shape::Line {
            from: Point::polar(c, r * 0.35, angle),
            to: Point::polar(c, r * 0.85, angle),
            stroke: Stroke::new(theme.accent, 3.0),
        });
        out.push(text(
            Point::new(c.x, zone.y + 62.0),
            &m.name,
            10.5,
            theme.label,
            Anchor::Middle,
        ));
        if !m.mappings.is_empty() {
            out.push(text(
                Point::new(c.x, zone.y + 74.0),
                &format!("{} map", m.mappings.len()),
                8.5,
                theme.label_dim,
                Anchor::Middle,
            ));
        }
    }
    let any_solo = doc.any_solo();
    for (i, chain) in doc.chains.iter().enumerate() {
        let zone = chain_zone(cell, i, doc.chains.len());
        let audible = chain.audible(any_solo);
        out.push(Shape::Rect {
            rect: zone,
            radius: 8.0,
            fill: Some(Paint::solid(chain.color.with_alpha(if audible {
                36
            } else {
                14
            }))),
            stroke: Some(Stroke::new(
                if doc.selected_chain == Some(i) {
                    chain.color
                } else {
                    theme.panel_edge
                },
                1.2,
            )),
        });
        out.push(text(
            Point::new(zone.x + 12.0, zone.y + 20.0),
            &chain.name,
            13.0,
            theme.label,
            Anchor::Start,
        ));
        chip(
            Rect::new(zone.x + zone.w - 92.0, zone.y + 8.0, 40.0, 20.0),
            "M",
            chain.mute,
            theme,
            &mut out,
        );
        chip(
            Rect::new(zone.x + zone.w - 46.0, zone.y + 8.0, 40.0, 20.0),
            "S",
            chain.solo,
            theme,
            &mut out,
        );
        // Tarjetas de dispositivo de la cadena, en fila.
        let mut x = zone.x + 12.0;
        for device in &chain.devices {
            let w = device.width().min(170.0);
            if x + w > zone.x + zone.w - 12.0 {
                break;
            }
            let card = Rect::new(x, zone.y + 32.0, w, zone.h - 44.0);
            out.push(Shape::Rect {
                rect: card,
                radius: 6.0,
                fill: Some(Paint::solid(Color::rgba(0, 0, 0, 80))),
                stroke: Some(Stroke::new(
                    device
                        .color
                        .with_alpha(if device.bypassed { 70 } else { 200 }),
                    1.2,
                )),
            });
            out.push(text(
                Point::new(card.x + 10.0, card.y + 20.0),
                &device.name,
                12.0,
                if device.bypassed {
                    theme.label_dim
                } else {
                    theme.label
                },
                Anchor::Start,
            ));
            out.push(text(
                Point::new(card.x + 10.0, card.y + 36.0),
                &device.kind,
                9.0,
                device.color,
                Anchor::Start,
            ));
            x += w + 10.0;
        }
    }
    out.push(editor_label(theme, cell, &comp.label));
    out
}
