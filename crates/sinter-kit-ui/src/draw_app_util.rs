//! Superficies de la capa aplicación: placa, texto y botón pequeño
//! derivados de los tokens del tema (funciona en temas claros y oscuros).

use crate::color::Color;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::theme::Theme;

/// ¿El tema es oscuro? Por luminancia del panel.
#[must_use]
pub fn is_dark(theme: &Theme) -> bool {
    let c = theme.panel_top;
    (u32::from(c.r) * 3 + u32::from(c.g) * 6 + u32::from(c.b)) < 1280
}

/// Superficie de trabajo (área de edición/lista) sobre el panel.
#[must_use]
pub fn surface(theme: &Theme) -> Color {
    if is_dark(theme) {
        theme.panel_bottom.darken(0.35)
    } else {
        theme.panel_top.lighten(0.55)
    }
}

/// Superficie elevada (tarjeta, menú, diálogo).
#[must_use]
pub fn raised(theme: &Theme) -> Color {
    if is_dark(theme) {
        theme.panel_top.lighten(0.10)
    } else {
        theme.panel_top.lighten(0.35)
    }
}

/// Placa contenedora de un componente de aplicación con título.
pub fn plate(theme: &Theme, cell: Rect, title: &str, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect: cell,
        radius: 10.0,
        fill: Some(Paint::Linear {
            from: Point::new(cell.x, cell.y),
            to: Point::new(cell.x, cell.y + cell.h),
            stops: vec![
                Stop::new(0.0, theme.panel_top.lighten(0.05)),
                Stop::new(1.0, theme.panel_bottom.darken(0.10)),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
    out.push(text(
        Point::new(cell.x + 14.0, cell.y + 22.0),
        title,
        10.5,
        theme.label_dim,
        Anchor::Start,
        true,
    ));
}

/// Texto de interfaz.
#[must_use]
pub fn text(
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
        letter_spacing: if bold { 1.4 } else { 0.2 },
    }
}

/// Botón pequeño de aplicación; `lit` = estado activo con color.
pub fn small_button(
    theme: &Theme,
    rect: Rect,
    label: &str,
    lit: Option<Color>,
    out: &mut Vec<Shape>,
) {
    let fill = match lit {
        Some(c) => c.darken(0.25),
        None => raised(theme),
    };
    out.push(Shape::Rect {
        rect,
        radius: 5.0,
        fill: Some(Paint::Linear {
            from: Point::new(rect.x, rect.y),
            to: Point::new(rect.x, rect.y + rect.h),
            stops: vec![
                Stop::new(0.0, fill.lighten(0.16)),
                Stop::new(1.0, fill.darken(0.18)),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    out.push(Shape::Line {
        from: Point::new(rect.x + 4.0, rect.y + 1.6),
        to: Point::new(rect.x + rect.w - 4.0, rect.y + 1.6),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 70), 1.1),
    });
    let color = if lit.is_some() {
        Color::rgb(255, 255, 255)
    } else {
        theme.label
    };
    out.push(text(
        Point::new(rect.center().x, rect.center().y + 4.0),
        label,
        11.0,
        color,
        Anchor::Middle,
        true,
    ));
}

/// Barra de scroll fina a la derecha de una lista.
pub fn scrollbar(
    theme: &Theme,
    area: Rect,
    total: usize,
    visible: usize,
    scroll: usize,
    out: &mut Vec<Shape>,
) {
    if total <= visible || visible == 0 {
        return;
    }
    let track = Rect::new(area.x + area.w - 7.0, area.y + 3.0, 4.0, area.h - 6.0);
    out.push(Shape::Rect {
        rect: track,
        radius: 2.0,
        fill: Some(Paint::solid(theme.label_dim.with_alpha(50))),
        stroke: None,
    });
    let thumb_h = (track.h * visible as f32 / total as f32).max(18.0);
    let max_scroll = (total - visible) as f32;
    let thumb_y = track.y + (track.h - thumb_h) * (scroll as f32 / max_scroll).clamp(0.0, 1.0);
    out.push(Shape::Rect {
        rect: Rect::new(track.x, thumb_y, track.w, thumb_h),
        radius: 2.0,
        fill: Some(Paint::solid(theme.label_dim.with_alpha(160))),
        stroke: None,
    });
}

/// Recorta un texto a un ancho aproximado en caracteres.
#[must_use]
pub fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.into()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
