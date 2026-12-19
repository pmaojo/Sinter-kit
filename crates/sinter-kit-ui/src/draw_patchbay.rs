//! Dibujo del patchbay: cajas de módulo, jacks (metálicos en temas
//! clásicos, banana de color en west coast) y cables con catenaria,
//! sombra y brillo. El cable fantasma y los resaltados de hover/selección
//! salen del estado de superficie del documento.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_patchbay_parts::{cable, cable_path, jack, plug, CableState};
use crate::editors::EditorDoc;
use crate::patchbay::{port_point, PatchBayDoc, SignalKind};
use crate::theme::Theme;

pub(crate) const JACK_R: f32 = 15.0;

pub(crate) fn text(
    pos: Point,
    content: &str,
    size: f32,
    color: Color,
    anchor: Anchor,
    bold: bool,
) -> Shape {
    Shape::Text {
        pos,
        content: content.into(),
        size,
        color,
        anchor,
        bold,
        letter_spacing: 1.1,
    }
}

/// Fondo de la celda y cajas de módulo con cabecera serigrafiada.
fn modules(theme: &Theme, cell: Rect, doc: &PatchBayDoc) -> Vec<Shape> {
    let mut out = vec![Shape::Rect {
        rect: cell.inset(2.0),
        radius: 10.0,
        fill: Some(Paint::Linear {
            from: Point::new(cell.x, cell.y),
            to: Point::new(cell.x, cell.y + cell.h),
            stops: vec![
                crate::display::Stop::new(0.0, theme.panel_top.lighten(0.05)),
                crate::display::Stop::new(1.0, theme.panel_bottom.darken(0.08)),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 1.4)),
    }];
    for m in &doc.modules {
        let r = Rect::new(
            cell.x + m.x * cell.w,
            cell.y + m.y * cell.h,
            m.w * cell.w,
            m.h * cell.h,
        );
        out.push(Shape::Rect {
            rect: Rect::new(r.x + 3.0, r.y + 5.0, r.w, r.h),
            radius: 8.0,
            fill: Some(Paint::solid(Color::rgba(0, 0, 0, 70))),
            stroke: None,
        });
        out.push(Shape::Rect {
            rect: r,
            radius: 8.0,
            fill: Some(Paint::Linear {
                from: Point::new(r.x, r.y),
                to: Point::new(r.x, r.y + r.h),
                stops: vec![
                    crate::display::Stop::new(0.0, theme.panel_top.lighten(0.13)),
                    crate::display::Stop::new(1.0, theme.panel_bottom.lighten(0.03)),
                ],
            }),
            stroke: Some(Stroke::new(theme.label_dim.with_alpha(120), 1.1)),
        });
        out.push(Shape::Line {
            from: Point::new(r.x + 10.0, r.y + 30.0),
            to: Point::new(r.x + r.w - 10.0, r.y + 30.0),
            stroke: Stroke::new(theme.label_dim.with_alpha(110), 1.0),
        });
        out.push(text(
            Point::new(r.center().x, r.y + 21.0),
            &m.label,
            13.0,
            theme.label,
            Anchor::Middle,
            true,
        ));
    }
    out
}

fn ring(center: Point, radius: f32, color: Color, width: f32) -> Shape {
    Shape::Circle {
        center,
        radius,
        fill: None,
        stroke: Some(Stroke::new(color, width)),
    }
}

/// Leyenda de señales abajo a la izquierda.
fn legend(theme: &Theme, cell: Rect) -> Vec<Shape> {
    let mut out = Vec::new();
    let mut x = cell.x + 22.0;
    let y = cell.y + cell.h - 18.0;
    for signal in SignalKind::ALL {
        out.push(Shape::Circle {
            center: Point::new(x, y - 3.5),
            radius: 5.0,
            fill: Some(Paint::solid(signal.color())),
            stroke: Some(Stroke::new(signal.color().darken(0.5), 0.8)),
        });
        let label = signal.name().to_uppercase();
        out.push(text(
            Point::new(x + 10.0, y),
            &label,
            10.0,
            theme.label_dim,
            Anchor::Start,
            true,
        ));
        x += 26.0 + label.len() as f32 * 8.4;
    }
    out
}

/// Dibuja el patchbay completo en su celda.
#[must_use]
pub fn draw_patchbay(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = PatchBayDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::PatchBay(doc)) => doc,
        _ => &fallback,
    };
    let banana = theme.name == "west_coast";
    let mut out = modules(theme, cell, doc);
    for port in &doc.ports {
        out.extend(jack(theme, port_point(cell, port), port, banana));
    }
    // Cables sobre los jacks; el seleccionado/hover encima del resto.
    let order: Vec<usize> = (0..doc.cables.len())
        .filter(|&i| Some(i) != doc.selected && Some(i) != doc.hover_cable)
        .chain(doc.hover_cable)
        .chain(doc.selected)
        .collect();
    for idx in order {
        let cable_doc = &doc.cables[idx];
        let (Some(f), Some(t)) = (doc.port(&cable_doc.from), doc.port(&cable_doc.to)) else {
            continue;
        };
        let state = if Some(idx) == doc.selected {
            CableState::Selected
        } else if Some(idx) == doc.hover_cable {
            CableState::Hover
        } else {
            CableState::Normal
        };
        out.extend(cable(
            theme,
            port_point(cell, f),
            port_point(cell, t),
            doc.cable_color(cable_doc),
            state,
        ));
        if state != CableState::Normal {
            for p in [f, t] {
                out.push(ring(port_point(cell, p), JACK_R + 7.0, theme.accent, 2.2));
            }
        }
    }
    // Fantasma: destinos compatibles con anillo, cable translúcido al puntero.
    if let Some(ghost) = &doc.ghost {
        if let Some(origin) = doc.port(&ghost.from) {
            for port in &doc.ports {
                if doc.compatible(&ghost.from, &port.id).is_ok()
                    && !doc.cables.iter().any(|c| c.to == port.id)
                {
                    out.push(ring(
                        port_point(cell, port),
                        JACK_R + 6.0,
                        port.signal.color().lighten(0.25),
                        2.4,
                    ));
                }
            }
            let a = port_point(cell, origin);
            let b = Point::new(cell.x + ghost.x * cell.w, cell.y + ghost.y * cell.h);
            let color = origin.signal.color();
            out.push(Shape::Path {
                cmds: cable_path(a, b, 2.0, 5.0),
                fill: None,
                stroke: Some(Stroke::new(Color::rgba(0, 0, 0, 70), 6.0)),
            });
            out.push(Shape::Path {
                cmds: cable_path(a, b, 0.0, 0.0),
                fill: None,
                stroke: Some(Stroke::new(color.with_alpha(205), 5.0)),
            });
            out.extend(plug(theme, a, color));
            out.extend(plug(theme, b, color));
            out.push(ring(a, JACK_R + 7.0, theme.accent, 2.2));
        }
    }
    if let Some(hover) = &doc.hover_port {
        if let Some(port) = doc.port(hover) {
            out.push(ring(
                port_point(cell, port),
                JACK_R + 6.0,
                theme.accent,
                2.4,
            ));
        }
    }
    out.extend(legend(theme, cell));
    out.push(text(
        Point::new(cell.x + cell.w - 18.0, cell.y + cell.h - 18.0),
        &comp.label,
        10.5,
        theme.label_dim,
        Anchor::End,
        true,
    ));
    out
}
