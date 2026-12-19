//! Panel completo a display list: fondo, título, tornillos y componentes.

use crate::component::{ComponentKind, Panel};
use crate::display::{Anchor, DisplayList, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_fader::{draw_button, draw_fader};
use crate::draw_knob::draw_knob;
use crate::draw_util::screw;
use crate::draw_vu::draw_vu_twin;
use crate::theme::Theme;

/// Dibuja el panel entero con el tema dado.
#[must_use]
pub fn draw_panel(panel: &Panel, theme: &Theme) -> DisplayList {
    let (w, h) = panel.size();
    let mut dl = DisplayList::new(w, h);
    dl.push(Shape::Rect {
        rect: Rect::new(0.0, 0.0, w, h),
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
        from: Point::new(16.0, 2.5),
        to: Point::new(w - 16.0, 2.5),
        stroke: Stroke::new(
            crate::color::Color::rgba(255, 255, 255, (80.0 * theme.relief) as u8),
            1.6,
        ),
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
        (18.0, 18.0),
        (w - 18.0, 18.0),
        (18.0, h - 18.0),
        (w - 18.0, h - 18.0),
    ] {
        dl.extend(screw(theme, Point::new(sx, sy), 6.0));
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
        };
        dl.push(Shape::Layer {
            id: comp.id.clone(),
            dynamic: true,
            shapes,
        });
    }
    dl
}
