//! Dibujo de la cadena de dispositivos: tarjetas horizontales con
//! bypass, colapso, mini knob y flechas de flujo entre tarjetas.

use crate::app_device::DeviceChainDoc;
use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{plate, raised, surface, text, truncate};
use crate::editors::EditorDoc;
use crate::theme::Theme;

pub const CARD_GAP: f32 = 26.0;

/// Rect de cada tarjeta en la cadena.
#[must_use]
pub fn device_card_rects(cell: Rect, doc: &DeviceChainDoc) -> Vec<Rect> {
    let mut x = cell.x + 14.0;
    doc.devices
        .iter()
        .map(|d| {
            let rect = Rect::new(x, cell.y + 38.0, d.width(), cell.h - 56.0);
            x += d.width() + CARD_GAP;
            rect
        })
        .collect()
}
/// LED de bypass de una tarjeta.
#[must_use]
pub fn device_bypass_rect(card: Rect) -> Rect {
    Rect::new(card.x + 10.0, card.y + 10.0, 22.0, 22.0)
}
/// Botón de colapso de una tarjeta.
#[must_use]
pub fn device_collapse_rect(card: Rect) -> Rect {
    Rect::new(card.x + card.w - 32.0, card.y + 10.0, 22.0, 22.0)
}

fn mini_knob(theme: &Theme, center: Point, value: f32, color: Color, out: &mut Vec<Shape>) {
    out.push(Shape::Circle {
        center,
        radius: 21.0,
        fill: Some(Paint::solid(surface(theme))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
    let angle = -135.0 + value.clamp(0.0, 1.0) * 270.0;
    let tip = Point::polar(center, 16.0, angle);
    out.push(Shape::Line {
        from: center,
        to: tip,
        stroke: Stroke::new(color, 3.0),
    });
    out.push(Shape::Circle {
        center,
        radius: 4.0,
        fill: Some(Paint::solid(theme.label)),
        stroke: None,
    });
}

/// Dibuja la cadena completa.
#[must_use]
pub fn draw_device_chain(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = DeviceChainDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::DeviceChain(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "DEVICE CHAIN", &mut out);
    let rects = device_card_rects(cell, doc);
    // Flechas de flujo entre tarjetas.
    for pair in rects.windows(2) {
        let y = pair[0].center().y;
        let from = Point::new(pair[0].x + pair[0].w + 4.0, y);
        let to = Point::new(pair[1].x - 4.0, y);
        out.push(Shape::Line {
            from,
            to,
            stroke: Stroke::new(theme.label_dim, 2.0),
        });
        out.push(Shape::Path {
            cmds: vec![
                PathCmd::Move(Point::new(to.x - 7.0, y - 5.0)),
                PathCmd::Line(to),
                PathCmd::Line(Point::new(to.x - 7.0, y + 5.0)),
            ],
            fill: None,
            stroke: Some(Stroke::new(theme.label_dim, 2.0)),
        });
    }
    for (i, (device, card)) in doc.devices.iter().zip(rects.iter()).enumerate() {
        let dim = device.bypassed;
        let body = if dim {
            raised(theme).darken(0.25)
        } else {
            raised(theme)
        };
        out.push(Shape::Rect {
            rect: *card,
            radius: 10.0,
            fill: Some(Paint::solid(body)),
            stroke: Some(Stroke::new(
                if doc.selected == Some(i) {
                    theme.accent
                } else {
                    theme.panel_edge
                },
                if doc.selected == Some(i) { 2.0 } else { 1.2 },
            )),
        });
        out.push(Shape::Rect {
            rect: Rect::new(card.x, card.y, card.w, 7.0),
            radius: 3.5,
            fill: Some(Paint::solid(device.color.with_alpha(if dim {
                90
            } else {
                255
            }))),
            stroke: None,
        });
        // Bypass: LED verde encendido = activo.
        let bypass = device_bypass_rect(*card);
        out.push(Shape::Circle {
            center: bypass.center(),
            radius: 8.0,
            fill: Some(Paint::solid(if dim {
                theme.label_dim.with_alpha(90)
            } else {
                Color::rgb(62, 204, 92)
            })),
            stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
        });
        if device.collapsed {
            out.push(text(
                Point::new(card.center().x, card.y + 62.0),
                &truncate(&device.kind, 6),
                10.0,
                theme.label_dim,
                Anchor::Middle,
                true,
            ));
            out.push(text(
                Point::new(card.center().x, card.y + card.h - 14.0),
                "›",
                16.0,
                theme.label,
                Anchor::Middle,
                true,
            ));
            continue;
        }
        out.push(text(
            Point::new(card.x + 42.0, card.y + 26.0),
            &truncate(&device.name, 15),
            13.5,
            if dim { theme.label_dim } else { theme.label },
            Anchor::Start,
            true,
        ));
        out.push(text(
            Point::new(card.x + 42.0, card.y + 44.0),
            &device.kind,
            9.5,
            theme.label_dim,
            Anchor::Start,
            true,
        ));
        out.push(text(
            Point::new(device_collapse_rect(*card).center().x, card.y + 27.0),
            "‹",
            16.0,
            theme.label_dim,
            Anchor::Middle,
            true,
        ));
        mini_knob(
            theme,
            Point::new(card.center().x, card.y + card.h - 42.0),
            device.value,
            device.color.with_alpha(if dim { 100 } else { 255 }),
            &mut out,
        );
        if dim {
            out.push(text(
                Point::new(card.center().x, card.y + card.h - 12.0),
                "BYPASSED",
                9.0,
                theme.label_dim,
                Anchor::Middle,
                true,
            ));
        }
    }
    // Tarjeta fantasma de añadir al final de la cadena.
    if let Some(last) = rects.last() {
        let add = Rect::new(last.x + last.w + CARD_GAP, last.y, 64.0, last.h);
        if add.x + add.w <= cell.x + cell.w - 14.0 {
            out.push(Shape::Rect {
                rect: add,
                radius: 10.0,
                fill: Some(Paint::solid(surface(theme).with_alpha(110))),
                stroke: Some(Stroke::new(theme.label_dim.with_alpha(120), 1.2)),
            });
            out.push(text(
                Point::new(add.center().x, add.center().y + 9.0),
                "+",
                26.0,
                theme.label_dim,
                Anchor::Middle,
                true,
            ));
        }
    }
    // Fantasma al reordenar.
    if doc.dragging {
        if let Some(idx) = doc.drag_device {
            let (x, y) = doc.drag_pos;
            let ghost = Rect::new(x - 60.0, y - 20.0, 150.0, 40.0);
            out.push(Shape::Rect {
                rect: ghost,
                radius: 8.0,
                fill: Some(Paint::solid(doc.devices[idx].color.with_alpha(210))),
                stroke: Some(Stroke::new(Color::rgb(255, 255, 255), 1.2)),
            });
            out.push(text(
                Point::new(ghost.center().x, ghost.center().y + 5.0),
                &truncate(&doc.devices[idx].name, 16),
                12.0,
                Color::rgb(255, 255, 255),
                Anchor::Middle,
                true,
            ));
        }
    }
    out
}
