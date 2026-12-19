//! Panel completo a display list: fondo, título, tornillos y componentes.

use crate::color::Color;
use crate::component::{ComponentKind, Panel, CHEEK_W, GAP, MARGIN, SECTION_H, TITLE_H};
use crate::display::{Anchor, DisplayList, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_fader::{draw_button, draw_fader};
use crate::draw_knob::draw_knob;
use crate::draw_rocker::draw_rocker;
use crate::draw_util::screw;
use crate::draw_vu::draw_vu_twin;
use crate::theme::Theme;

/// Lateral de madera con veta procedural y sombra interior.
fn cheek(theme: &Theme, x: f32, h: f32, flip: bool) -> Vec<Shape> {
    let mut shapes = vec![Shape::Rect {
        rect: Rect::new(x, 0.0, CHEEK_W, h),
        radius: 14.0,
        fill: Some(Paint::Linear {
            from: Point::new(x, 0.0),
            to: Point::new(x + CHEEK_W, 0.0),
            stops: if flip {
                vec![
                    Stop::new(0.0, theme.cheek_dark),
                    Stop::new(0.75, theme.cheek),
                    Stop::new(1.0, theme.cheek.lighten(0.14)),
                ]
            } else {
                vec![
                    Stop::new(0.0, theme.cheek.lighten(0.14)),
                    Stop::new(0.25, theme.cheek),
                    Stop::new(1.0, theme.cheek_dark),
                ]
            },
        }),
        stroke: None,
    }];
    // Veta: líneas verticales onduladas deterministas, sin bitmap.
    for i in 0..7 {
        let gx = x + 4.0 + i as f32 * 4.6;
        let wob = ((i * 37) % 5) as f32 - 2.0;
        shapes.push(Shape::Path {
            cmds: vec![
                crate::display::PathCmd::Move(Point::new(gx, 6.0)),
                crate::display::PathCmd::Quad(
                    Point::new(gx + wob, h * 0.35),
                    Point::new(gx - wob * 0.6, h * 0.62),
                ),
                crate::display::PathCmd::Quad(
                    Point::new(gx + wob * 0.8, h * 0.85),
                    Point::new(gx, h - 6.0),
                ),
            ],
            fill: None,
            stroke: Some(Stroke::new(
                theme
                    .cheek_dark
                    .with_alpha(if i % 2 == 0 { 90 } else { 55 }),
                1.1,
            )),
        });
    }
    shapes
}

/// Dibuja el panel entero con el tema dado.
#[must_use]
pub fn draw_panel(panel: &Panel, theme: &Theme) -> DisplayList {
    let (w, h) = panel.size();
    let cheek_w = if panel.wood_cheeks { CHEEK_W } else { 0.0 };
    let mut dl = DisplayList::new(w, h);
    if panel.wood_cheeks {
        dl.extend(cheek(theme, 0.0, h, false));
        dl.extend(cheek(theme, w - CHEEK_W, h, true));
    }
    dl.push(Shape::Rect {
        rect: Rect::new(cheek_w, 0.0, w - cheek_w * 2.0, h),
        radius: 14.0,
        fill: Some(Paint::Linear {
            from: Point::new(0.0, 0.0),
            to: Point::new(0.0, h),
            stops: vec![
                Stop::new(0.0, theme.panel_top),
                Stop::new(1.0, theme.panel_bottom),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 2.0)),
    });
    // Luz rasante superior del panel.
    dl.push(Shape::Line {
        from: Point::new(cheek_w + 16.0, 2.5),
        to: Point::new(w - cheek_w - 16.0, 2.5),
        stroke: Stroke::new(Color::rgba(255, 255, 255, (80.0 * theme.relief) as u8), 1.6),
    });
    dl.push(Shape::Text {
        pos: Point::new(w / 2.0, 32.0),
        content: panel.title.clone(),
        size: 19.0,
        color: theme.label,
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: 4.0,
    });
    for (sx, sy) in [
        (cheek_w + 18.0, 18.0),
        (w - cheek_w - 18.0, 18.0),
        (cheek_w + 18.0, h - 18.0),
        (w - cheek_w - 18.0, h - 18.0),
    ] {
        dl.extend(screw(theme, Point::new(sx, sy), 6.0));
    }
    // Secciones: etiqueta en mayúsculas y línea divisoria fina.
    let mut y = TITLE_H;
    for (i, row) in panel.rows.iter().enumerate() {
        if let Some(name) = panel.section(i) {
            let x = cheek_w + MARGIN;
            dl.push(Shape::Text {
                pos: Point::new(x, y + 19.0),
                content: name.to_uppercase(),
                size: 13.5,
                color: theme.label,
                anchor: Anchor::Start,
                bold: true,
                letter_spacing: 3.0,
            });
            let text_w = name.len() as f32 * 12.5 + 18.0;
            dl.push(Shape::Line {
                from: Point::new(x + text_w, y + 15.0),
                to: Point::new(w - cheek_w - MARGIN, y + 15.0),
                stroke: Stroke::new(theme.label_dim.with_alpha(150), 1.0),
            });
            y += SECTION_H;
        }
        y += row.iter().map(|c| c.cell_size().1).fold(0.0, f32::max) + GAP;
    }
    // Fondo, título y tornillos: capa estática cacheable por los renderers.
    let background = std::mem::take(&mut dl.shapes);
    dl.push(Shape::Layer {
        id: "panel".into(),
        dynamic: false,
        shapes: background,
    });
    // Cada control es su propia capa dinámica: al girar un knob solo se
    // re-tesela/repinta ese control, no el panel entero.
    let rects = panel.layout();
    for (comp, cell) in panel.rows.iter().flatten().zip(rects.iter()) {
        let shapes = match comp.kind {
            ComponentKind::Knob(model) => draw_knob(theme, *cell, comp, model),
            ComponentKind::Fader(model) => draw_fader(theme, *cell, comp, model),
            ComponentKind::VuTwin => draw_vu_twin(theme, *cell, comp),
            ComponentKind::Button(color) => draw_button(theme, *cell, comp, color),
            ComponentKind::Rocker(model) => draw_rocker(theme, *cell, comp, model),
        };
        dl.push(Shape::Layer {
            id: comp.id.clone(),
            dynamic: true,
            shapes,
        });
    }
    dl
}
