//! Botones clásicos: pulsador con LED, membrana táctil sellada y
//! selector con enclavamiento (referencia de Pelayo, 2026-12-19).

use crate::color::Color;
use crate::component::Component;
use crate::display::{Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_switches::led_shapes;
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

pub use crate::draw_membrane::draw_membrane_button;

const CREAM: Color = Color::rgb(232, 224, 204);
const HOUSING: Color = Color::rgb(30, 29, 27);

pub(crate) fn rr(rect: Rect, radius: f32, fill: Option<Paint>, stroke: Option<Stroke>) -> Shape {
    Shape::Rect {
        rect,
        radius,
        fill,
        stroke,
    }
}

pub(crate) fn hline(x0: f32, x1: f32, y: f32, color: Color, w: f32) -> Shape {
    Shape::Line {
        from: Point::new(x0, y),
        to: Point::new(x1, y),
        stroke: Stroke::new(color, w),
    }
}

/// Carcasa negra con bisel y cap crema con canto, compartidos por
/// pulsador y selector. `sink` hunde el cap en la carcasa y acorta
/// su pared lateral visible: libre alto, enclavado casi a ras.
fn cream_cap(theme: &Theme, cell: Rect, sink: f32, accent: Option<Color>) -> Vec<Shape> {
    let cx = cell.center().x;
    let housing = Rect::new(cx - 35.0, cell.y + 24.0, 70.0, 54.0);
    let cap = Rect::new(cx - 28.0, cell.y + 12.0 + sink, 56.0, 44.0 - sink * 0.25);
    let wall = (9.0 - sink).max(1.5);
    let (lx, ly) = theme.light.direction();
    let mut out = vec![contact_shadow(
        theme,
        Point::new(cx, cell.y + 58.0),
        40.0,
        29.0,
    )];
    // Carcasa: extrusión inferior oscura + cara superior con bisel.
    out.push(rr(
        Rect::new(housing.x, housing.y + 5.0, housing.w, housing.h),
        8.0,
        Some(Paint::solid(HOUSING.darken(0.5))),
        Some(Stroke::new(Color::rgb(4, 4, 4), 1.2)),
    ));
    out.push(rr(
        housing,
        8.0,
        Some(Paint::lit(
            housing.center(),
            42.0,
            (lx, ly),
            HOUSING.lighten(0.40),
            HOUSING.darken(0.45),
        )),
        Some(Stroke::new(Color::rgb(5, 5, 5), 1.3)),
    ));
    // Hueco donde se asienta el cap: marco negro visible alrededor.
    out.push(rr(
        housing.inset(4.5),
        6.0,
        Some(Paint::solid(Color::rgb(11, 11, 11))),
        Some(Stroke::new(Color::rgba(255, 255, 255, 34), 1.0)),
    ));
    out.push(hline(
        housing.x + 7.0,
        housing.x + housing.w - 7.0,
        housing.y + 2.0,
        Color::rgba(255, 255, 255, 84),
        1.6,
    ));
    // Sombra del cap alto sobre el hueco; desaparece al hundirse.
    if sink < 2.0 {
        out.push(Shape::Shadow {
            center: Point::new(cap.center().x + 3.0, cap.center().y + wall + 2.0),
            rx: 30.0,
            ry: 24.0,
            alpha: theme.shadow_alpha * 0.55,
        });
    }
    // Pared lateral del cap (canto): luz a la izquierda, sombra a la derecha.
    out.push(rr(
        Rect::new(cap.x + 0.5, cap.y + cap.h - 5.0, cap.w - 1.0, wall + 5.0),
        5.0,
        Some(Paint::Linear {
            from: Point::new(cap.x, cap.y),
            to: Point::new(cap.x + cap.w, cap.y),
            stops: vec![
                Stop::new(0.0, CREAM.darken(0.20)),
                Stop::new(0.45, CREAM.darken(0.40)),
                Stop::new(1.0, CREAM.darken(0.60)),
            ],
        }),
        Some(Stroke::new(CREAM.darken(0.68), 1.1)),
    ));
    // Cara superior crema: gradiente suave, bisel interior y filo de luz.
    out.push(rr(
        cap,
        6.0,
        Some(Paint::lit(
            cap.center(),
            34.0,
            (lx, ly),
            CREAM.lighten(0.13),
            CREAM.darken(0.24),
        )),
        Some(Stroke::new(CREAM.darken(0.60), 1.2)),
    ));
    out.push(rr(
        cap.inset(4.5),
        4.5,
        None,
        Some(Stroke::new(CREAM.darken(0.18), 1.0)),
    ));
    out.push(hline(
        cap.x + 7.0,
        cap.x + cap.w - 7.0,
        cap.y + 2.2,
        Color::rgba(255, 255, 255, if sink < 2.0 { 165 } else { 80 }),
        1.8,
    ));
    out.push(hline(
        cap.x + 7.0,
        cap.x + cap.w - 7.0,
        cap.y + cap.h - 3.0,
        Color::rgba(0, 0, 0, 48),
        1.6,
    ));
    if let Some(color) = accent {
        // Franja indicadora de enclavamiento en la cara.
        let stripe = Rect::new(cap.x + 11.0, cap.y + cap.h - 10.0, cap.w - 22.0, 4.5);
        out.push(rr(stripe, 2.2, Some(Paint::solid(color)), None));
        out.push(hline(
            stripe.x + 2.0,
            stripe.x + stripe.w - 2.0,
            stripe.y + 1.0,
            Color::rgba(255, 255, 255, 110),
            1.2,
        ));
    }
    out
}

/// Pulsador momentáneo con LED integrado: reposo alto y apagado,
/// activo hundido con la lente encendida (halo contenido).
#[must_use]
pub fn draw_led_button(theme: &Theme, cell: Rect, comp: &Component, color: Color) -> Vec<Shape> {
    let on = comp.value >= 0.5;
    // aux > 0.5: playhead del secuenciador sobre este paso.
    let head = comp.aux > 0.5;
    let sink = if on { 3.5 } else { 0.0 };
    let mut out = cream_cap(theme, cell, sink, None);
    if head {
        out.push(rr(
            Rect::new(cell.x + 6.0, cell.y + 8.0, cell.w - 12.0, cell.h - 30.0),
            8.0,
            None,
            Some(Stroke::new(theme.accent, 2.4)),
        ));
    }
    out.extend(led_shapes(
        theme,
        Point::new(cell.center().x, cell.y + 27.0 + sink),
        5.2,
        color,
        if on {
            1.0
        } else if head {
            0.45
        } else {
            0.0
        },
    ));
    out.push(label(theme, cell, &comp.label));
    out
}

/// Selector con enclavamiento: libre alto con canto y sombra;
/// enclavado visiblemente hundido en su marco, con franja indicadora.
#[must_use]
pub fn draw_latching_button(
    theme: &Theme,
    cell: Rect,
    comp: &Component,
    color: Color,
) -> Vec<Shape> {
    let latched = comp.value >= 0.5;
    let sink = if latched { 9.0 } else { 0.0 };
    let mut out = cream_cap(theme, cell, sink, latched.then_some(color));
    out.push(label(theme, cell, &comp.label));
    out
}

/// Botón de preset rectangular coloreado: cap con canto y brillo según
/// la luz fija del tema; seleccionado queda hundido, saturado y con
/// anillo de luz. La etiqueta va serigrafiada sobre el cap.
#[must_use]
pub fn draw_preset_button(theme: &Theme, cell: Rect, comp: &Component, color: Color) -> Vec<Shape> {
    let on = comp.value >= 0.5;
    let sink = if on { 3.0 } else { 0.0 };
    let cx = cell.center().x;
    let socket = Rect::new(cx - 26.0, cell.y + 16.0, 52.0, 42.0);
    let cap = Rect::new(cx - 23.0, cell.y + 10.0 + sink, 46.0, 40.0);
    let body = if on {
        color.lighten(0.10)
    } else {
        color.darken(0.16)
    };
    let mut out = vec![contact_shadow(
        theme,
        Point::new(cx, cell.y + 52.0),
        30.0,
        20.0,
    )];
    out.push(rr(
        socket,
        6.0,
        Some(Paint::solid(HOUSING.darken(0.35))),
        Some(Stroke::new(Color::rgb(4, 4, 4), 1.2)),
    ));
    if on {
        out.push(rr(
            cap.inset(-2.5),
            7.0,
            None,
            Some(Stroke::new(color.lighten(0.55).with_alpha(220), 2.2)),
        ));
    }
    // Pared inferior del cap: extrusión oscura que se acorta al hundirse.
    out.push(rr(
        Rect::new(cap.x, cap.y + 5.0 - sink, cap.w, cap.h),
        6.0,
        Some(Paint::solid(body.darken(0.45))),
        None,
    ));
    out.push(rr(
        cap,
        6.0,
        Some(Paint::Linear {
            from: Point::new(cap.x, cap.y),
            to: Point::new(cap.x, cap.y + cap.h),
            stops: vec![
                Stop::new(0.0, body.lighten(0.30)),
                Stop::new(0.45, body),
                Stop::new(1.0, body.darken(0.22)),
            ],
        }),
        Some(Stroke::new(body.darken(0.55), 1.0)),
    ));
    // Brillo superior hacia la luz y serigrafía del número/nombre.
    out.push(hline(
        cap.x + 5.0,
        cap.x + cap.w - 5.0,
        cap.y + 3.0,
        Color::rgba(255, 255, 255, if on { 150 } else { 95 }),
        1.6,
    ));
    out.push(Shape::Text {
        pos: Point::new(cx, cap.center().y + 5.5),
        content: comp.label.clone(),
        size: 15.0,
        color: Color::rgba(255, 255, 255, 235),
        anchor: crate::display::Anchor::Middle,
        bold: true,
        letter_spacing: 0.5,
    });
    out
}
