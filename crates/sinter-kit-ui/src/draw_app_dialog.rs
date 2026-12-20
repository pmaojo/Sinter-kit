//! Dibujo del diálogo modal con velo y foco.

use crate::app_controls::DialogDoc;
use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{plate, raised, small_button, text, truncate};
use crate::editors::EditorDoc;
use crate::theme::Theme;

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

/// Botones del diálogo.
#[must_use]
pub fn dialog_button_rects(cell: Rect, buttons: usize) -> Vec<Rect> {
    let w = 104.0;
    let total = buttons as f32 * w + (buttons.saturating_sub(1)) as f32 * 10.0;
    let x = cell.x + cell.w - 28.0 - total;
    (0..buttons)
        .map(|i| Rect::new(x + i as f32 * (w + 10.0), cell.y + cell.h - 62.0, w, 36.0))
        .collect()
}
/// Botón para reabrir el diálogo cuando está cerrado.
#[must_use]
pub fn dialog_reopen_rect(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 34.0, 150.0, 32.0)
}

/// Dibuja el diálogo modal (velo + tarjeta centrada en su celda).
#[must_use]
pub fn draw_modal_dialog(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = DialogDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::ModalDialog(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "DIALOG", &mut out);
    if !doc.open {
        small_button(
            theme,
            dialog_reopen_rect(cell),
            "Open dialog",
            None,
            &mut out,
        );
        if let Some(result) = doc.result.and_then(|i| doc.buttons.get(i)) {
            out.push(text(
                Point::new(cell.x + 14.0, cell.y + 92.0),
                &format!("Result: {result}"),
                12.0,
                theme.accent,
                Anchor::Start,
                true,
            ));
        }
        return out;
    }
    // Velo modal sobre la celda y tarjeta elevada.
    out.push(Shape::Rect {
        rect: cell.inset(6.0),
        radius: 10.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 120))),
        stroke: None,
    });
    let card = Rect::new(cell.x + 28.0, cell.y + 34.0, cell.w - 56.0, cell.h - 62.0);
    floating_plate(theme, card, &mut out);
    out.push(text(
        Point::new(card.x + 22.0, card.y + 38.0),
        &doc.title,
        17.0,
        theme.label,
        Anchor::Start,
        true,
    ));
    out.push(text(
        Point::new(card.x + 22.0, card.y + 68.0),
        &truncate(&doc.message, 52),
        12.5,
        theme.label_dim,
        Anchor::Start,
        false,
    ));
    for (i, (label, rect)) in doc
        .buttons
        .iter()
        .zip(dialog_button_rects(cell, doc.buttons.len()))
        .enumerate()
    {
        let primary = i + 1 == doc.buttons.len();
        small_button(
            theme,
            rect,
            label,
            primary.then_some(if label == "Delete" {
                theme.danger
            } else {
                theme.accent
            }),
            &mut out,
        );
        if doc.focused == i {
            out.push(Shape::Rect {
                rect: rect.inset(-3.0),
                radius: 8.0,
                fill: None,
                stroke: Some(Stroke::new(theme.accent, 1.8)),
            });
        }
    }
    out
}
