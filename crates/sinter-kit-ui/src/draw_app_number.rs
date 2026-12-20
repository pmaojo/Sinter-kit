//! Dibujo del campo numérico editable con barra de rango.

use crate::app_number::NumberFieldDoc;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{plate, surface, text};
use crate::editors::EditorDoc;
use crate::theme::Theme;

/// Campo del número editable.
#[must_use]
pub fn number_field_rect(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 34.0, cell.w - 28.0, 40.0)
}

/// Dibuja el campo numérico con barra de rango.
#[must_use]
pub fn draw_number_field(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = NumberFieldDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::NumberField(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "NUMBER", &mut out);
    let field = number_field_rect(cell);
    out.push(Shape::Rect {
        rect: field,
        radius: 7.0,
        fill: Some(Paint::solid(surface(theme))),
        stroke: Some(Stroke::new(
            if doc.editing.is_some() {
                theme.accent
            } else {
                theme.panel_edge
            },
            1.4,
        )),
    });
    out.push(text(
        Point::new(field.center().x, field.center().y + 6.0),
        &doc.display_text(),
        16.0,
        theme.label,
        Anchor::Middle,
        true,
    ));
    // Barra de rango bajo el campo.
    let span = (doc.max - doc.min).abs().max(f64::EPSILON);
    let t = ((doc.value - doc.min) / span).clamp(0.0, 1.0) as f32;
    let bar = Rect::new(field.x, field.y + field.h + 10.0, field.w, 5.0);
    out.push(Shape::Rect {
        rect: bar,
        radius: 2.5,
        fill: Some(Paint::solid(theme.label_dim.with_alpha(60))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect: Rect::new(bar.x, bar.y, bar.w * t, bar.h),
        radius: 2.5,
        fill: Some(Paint::solid(theme.accent)),
        stroke: None,
    });
    out
}
