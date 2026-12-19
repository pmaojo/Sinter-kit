//! Piezas tipo micro-sinte: dial de programa con categorías radiales,
//! botón translúcido retroiluminado y mini LCD a color con gráfica.
//! Diseño propio desde referencia interna; sin marca ni layout copiado.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_buttons::rr;
use crate::draw_util::{brushed_disc, contact_shadow, label, specular_arc};
use crate::theme::Theme;

#[rustfmt::skip]
const DEFAULT_CATS: [&str; 8] = ["HOUSE/DISCO", "HIPHOP/SOUL", "FUNK/SOUL", "POP/ROCK",
    "AMBIENT/ELECTRONICA", "TECHNO/TRANCE", "DNB/DUBSTEP", "GAME/SFX"];

pub(crate) fn text(
    pos: Point,
    s: &str,
    size: f32,
    color: Color,
    anchor: Anchor,
    bold: bool,
) -> Shape {
    Shape::Text {
        pos,
        content: s.into(),
        size,
        color,
        anchor,
        bold,
        letter_spacing: 0.6,
    }
}

/// Dial grande de programa: disco de aluminio cepillado con puntero y
/// etiquetas de categoría en arco; la elegida se ilumina en acento.
#[must_use]
pub fn draw_program_dial(theme: &Theme, cell: Rect, comp: &Component, n: u8) -> Vec<Shape> {
    let cats: Vec<&str> = if comp.text.trim().is_empty() {
        DEFAULT_CATS.to_vec()
    } else {
        comp.text.split('|').map(str::trim).collect()
    };
    let count = usize::from(n.clamp(2, 12)).min(cats.len().max(2));
    let steps = (count - 1) as f32;
    let selected = (comp.value.clamp(0.0, 1.0) * steps).round() as usize;
    let center = Point::new(cell.center().x, cell.y + 96.0);
    let radius = 46.0;
    let mut out = vec![contact_shadow(theme, center, radius + 8.0, radius * 0.72)];
    // Etiquetas radiales: arco de -132° a +132°, ancladas hacia fuera.
    for (i, cat) in cats.iter().take(count).enumerate() {
        let angle = -132.0 + 264.0 * i as f32 / steps;
        let on = i == selected;
        let tick_from = Point::polar(center, radius + 9.0, angle);
        let tick_to = Point::polar(center, radius + if on { 19.0 } else { 15.0 }, angle);
        out.push(Shape::Line {
            from: tick_from,
            to: tick_to,
            stroke: Stroke::new(
                if on {
                    theme.accent
                } else {
                    theme.tick.with_alpha(150)
                },
                if on { 2.6 } else { 1.4 },
            ),
        });
        let pos = Point::polar(center, radius + 26.0, angle);
        let anchor = if angle < -18.0 {
            Anchor::End
        } else if angle > 18.0 {
            Anchor::Start
        } else {
            Anchor::Middle
        };
        out.push(text(
            Point::new(pos.x, pos.y + 4.0),
            cat,
            10.5,
            if on {
                theme.label_accent
            } else {
                theme.label_dim
            },
            anchor,
            on,
        ));
    }
    // Cuerpo: anillo oscuro, disco cepillado y puntero hacia la categoría.
    out.push(Shape::Circle {
        center,
        radius: radius + 5.0,
        fill: Some(Paint::solid(Color::rgb(22, 21, 24))),
        stroke: Some(Stroke::new(Color::rgb(8, 8, 10), 1.4)),
    });
    out.extend(brushed_disc(
        theme,
        center,
        radius,
        Color::rgb(196, 196, 200),
    ));
    out.push(specular_arc(theme, center, radius - 3.0, 2.4));
    let angle = -132.0 + 264.0 * selected as f32 / steps;
    out.push(Shape::Line {
        from: Point::polar(center, radius * 0.45, angle),
        to: Point::polar(center, radius - 7.0, angle),
        stroke: Stroke::new(Color::rgb(28, 27, 30), 4.2),
    });
    out.push(Shape::Circle {
        center: Point::polar(center, radius - 11.0, angle),
        radius: 4.6,
        fill: Some(Paint::solid(theme.accent)),
        stroke: Some(Stroke::new(Color::rgb(20, 19, 22), 1.0)),
    });
    out.push(Shape::Circle {
        center,
        radius: 9.0,
        fill: Some(Paint::lit(
            center,
            9.0,
            theme.light.direction(),
            Color::rgb(228, 228, 232),
            Color::rgb(120, 120, 126),
        )),
        stroke: Some(Stroke::new(Color::rgb(70, 70, 76), 1.0)),
    });
    out.push(label(theme, cell, &comp.label));
    out
}
/// Botón translúcido retroiluminado: apagado es humo lavanda/verde
/// apagado; encendido brilla desde dentro con halo sobre el panel.
#[must_use]
pub fn draw_backlit_button(
    theme: &Theme,
    cell: Rect,
    comp: &Component,
    color: Color,
) -> Vec<Shape> {
    let on = comp.value >= 0.5;
    let cx = cell.center().x;
    let socket = Rect::new(cx - 27.0, cell.y + 18.0, 54.0, 34.0);
    let cap = Rect::new(
        cx - 24.0,
        cell.y + 14.0 + if on { 2.0 } else { 0.0 },
        48.0,
        32.0,
    );
    let mut out = vec![contact_shadow(
        theme,
        Point::new(cx, cell.y + 48.0),
        30.0,
        16.0,
    )];
    if on {
        // Halo de luz que se escapa al panel alrededor del capuchón.
        out.push(Shape::Ellipse {
            center: cap.center(),
            rx: 44.0,
            ry: 30.0,
            fill: Some(Paint::Radial {
                center: cap.center(),
                radius: 46.0,
                stops: vec![
                    Stop::new(0.0, color.with_alpha(120)),
                    Stop::new(0.65, color.with_alpha(44)),
                    Stop::new(1.0, color.with_alpha(0)),
                ],
            }),
            stroke: None,
        });
    }
    out.push(rr(
        socket,
        5.0,
        Some(Paint::solid(Color::rgb(24, 23, 26))),
        Some(Stroke::new(Color::rgb(8, 8, 10), 1.2)),
    ));
    let body = if on {
        color.lighten(0.28)
    } else {
        color.mix(Color::rgb(52, 50, 58), 0.72)
    };
    out.push(rr(
        cap,
        5.0,
        Some(Paint::Radial {
            center: cap.center(),
            radius: cap.w * 0.72,
            stops: vec![
                Stop::new(0.0, body.lighten(if on { 0.42 } else { 0.10 })),
                Stop::new(0.62, body),
                Stop::new(1.0, body.darken(0.30)),
            ],
        }),
        Some(Stroke::new(body.darken(0.5), 1.0)),
    ));
    // Filamento interior visible a través del translúcido y brillo de cristal.
    out.push(Shape::Ellipse {
        center: cap.center(),
        rx: 11.0,
        ry: 5.5,
        fill: Some(Paint::solid(if on {
            Color::rgba(255, 255, 255, 150)
        } else {
            color.with_alpha(70)
        })),
        stroke: None,
    });
    out.push(Shape::Line {
        from: Point::new(cap.x + 6.0, cap.y + 4.0),
        to: Point::new(cap.x + cap.w - 6.0, cap.y + 4.0),
        stroke: Stroke::new(Color::rgba(255, 255, 255, if on { 170 } else { 80 }), 1.5),
    });
    out.push(label(theme, cell, &comp.label));
    out
}
