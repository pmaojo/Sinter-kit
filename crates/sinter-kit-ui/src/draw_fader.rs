//! Faders y botón redondo: ranura con escala fina, cap con canto, surco
//! central y estrías sutiles dibujadas (sin textura tipo persiana).

use crate::color::Color;
use crate::component::{Component, FaderModel};
use crate::display::{arc_path, Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_fader_cap::cap;
use crate::draw_util::{contact_shadow, label, screw};
use crate::theme::Theme;

pub(crate) const BLACK: Color = Color::rgb(32, 31, 34);
pub(crate) const CAP_GRAY: Color = Color::rgb(164, 166, 170);

/// Dibuja un fader vertical en su celda.
#[must_use]
pub fn draw_fader(theme: &Theme, cell: Rect, comp: &Component, model: FaderModel) -> Vec<Shape> {
    let mut out = Vec::new();
    match model {
        FaderModel::PanelBank => bank(theme, cell, comp, &mut out),
        FaderModel::MixerConcave => single(theme, cell, comp.value, None, &mut out),
        FaderModel::ChunkyColor(color) => single(theme, cell, comp.value, Some(color), &mut out),
        FaderModel::SlimColor(color) => slim(theme, cell, comp.value, color, &mut out),
    }
    out.push(label(theme, cell, &comp.label));
    out
}

pub(crate) fn vgrad(x: f32, y0: f32, y1: f32, stops: Vec<(f32, Color)>) -> Paint {
    Paint::Linear {
        from: Point::new(x, y0),
        to: Point::new(x, y1),
        stops: stops.into_iter().map(|(at, c)| Stop::new(at, c)).collect(),
    }
}

/// Ranura hundida + serigrafía fina a ambos lados.
fn slot(theme: &Theme, cx: f32, top: f32, bottom: f32, out: &mut Vec<Shape>) {
    for i in 0..=10 {
        let y = top + (bottom - top) * i as f32 / 10.0;
        let major = i % 5 == 0;
        let len = if major { 9.5 } else { 5.5 };
        for side in [-1.0, 1.0] {
            out.push(Shape::Line {
                from: Point::new(cx + side * 7.5, y),
                to: Point::new(cx + side * (7.5 + len), y),
                stroke: Stroke::new(
                    theme.tick.with_alpha(if major { 215 } else { 150 }),
                    if major { 1.35 } else { 0.9 },
                ),
            });
        }
    }
    out.push(Shape::Rect {
        rect: Rect::new(cx - 2.6, top, 5.2, bottom - top),
        radius: 2.6,
        fill: Some(Paint::solid(Color::rgb(13, 12, 14))),
        stroke: Some(Stroke::new(theme.panel_edge, 0.9)),
    });
    // Filo de la ranura hacia la luz y sombra en el lado contrario.
    let (lx, _) = theme.light.direction();
    for (side, color) in [
        (lx.signum(), Color::rgba(255, 255, 255, 52)),
        (-lx.signum(), Color::rgba(0, 0, 0, 90)),
    ] {
        out.push(Shape::Line {
            from: Point::new(cx + side * 3.1, top + 2.0),
            to: Point::new(cx + side * 3.1, bottom - 2.0),
            stroke: Stroke::new(color, 0.9),
        });
    }
}

/// Estrías horizontales apenas insinuadas sobre una banda del cap.
pub(crate) fn ribs(rect: Rect, y0: f32, y1: f32, dark: bool, out: &mut Vec<Shape>) {
    let mut y = y0;
    while y < y1 {
        let color = if dark {
            Color::rgba(0, 0, 0, 26)
        } else {
            Color::rgba(255, 255, 255, 20)
        };
        out.push(Shape::Line {
            from: Point::new(rect.x + 3.5, y),
            to: Point::new(rect.x + rect.w - 3.5, y),
            stroke: Stroke::new(color, 0.8),
        });
        y += 3.1;
    }
}

fn single(theme: &Theme, cell: Rect, value: f32, color: Option<Color>, out: &mut Vec<Shape>) {
    let cx = cell.center().x;
    let (top, bottom) = (cell.y + 22.0, cell.y + cell.h - 44.0);
    slot(theme, cx, top, bottom, out);
    let cy = bottom - value.clamp(0.0, 1.0) * (bottom - top);
    cap(
        theme,
        cx,
        cy,
        if color.is_some() { 52.0 } else { 46.0 },
        color,
        out,
    );
}

fn bank(theme: &Theme, cell: Rect, comp: &Component, out: &mut Vec<Shape>) {
    let plate = Rect::new(cell.x + 4.0, cell.y + 6.0, cell.w - 8.0, cell.h - 34.0);
    out.push(Shape::Rect {
        rect: Rect::new(plate.x, plate.y + 2.0, plate.w, plate.h),
        radius: 8.0,
        fill: Some(Paint::solid(theme.panel_edge)),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect: plate,
        radius: 8.0,
        fill: Some(vgrad(
            plate.x,
            plate.y,
            plate.y + plate.h,
            vec![
                (0.0, theme.panel_top.lighten(0.08)),
                (1.0, theme.panel_bottom.lighten(0.03)),
            ],
        )),
        stroke: Some(Stroke::new(theme.panel_edge, 1.1)),
    });
    out.push(Shape::Line {
        from: Point::new(plate.x + 10.0, plate.y + 1.6),
        to: Point::new(plate.x + plate.w - 10.0, plate.y + 1.6),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 46), 1.1),
    });
    for (sx, sy) in [
        (plate.x + 11.0, plate.y + 11.0),
        (plate.x + plate.w - 11.0, plate.y + 11.0),
        (plate.x + 11.0, plate.y + plate.h - 11.0),
        (plate.x + plate.w - 11.0, plate.y + plate.h - 11.0),
    ] {
        out.extend(screw(theme, Point::new(sx, sy), 5.0));
    }
    let values = [comp.value, 0.72, 0.38, comp.value_r];
    for (i, v) in values.iter().enumerate() {
        let cx = plate.x + plate.w * (i as f32 + 0.5) / 4.0;
        let (top, bottom) = (plate.y + 20.0, plate.y + plate.h - 30.0);
        slot(theme, cx, top, bottom, out);
        let cy = bottom - v.clamp(0.0, 1.0) * (bottom - top);
        cap(theme, cx, cy, 34.0, None, out);
        out.push(Shape::Text {
            pos: Point::new(cx, plate.y + plate.h - 8.0),
            content: format!("F{}", i + 1),
            size: 10.0,
            color: theme.label_dim,
            anchor: Anchor::Middle,
            bold: true,
            letter_spacing: 1.0,
        });
    }
}

/// Botón redondo con anillo metálico, cap mate y símbolo power estándar
/// (arco abierto arriba atravesado por el trazo vertical).
#[must_use]
pub fn draw_button(theme: &Theme, cell: Rect, comp: &Component, color: Color) -> Vec<Shape> {
    let c = Point::new(cell.center().x, cell.y + 42.0);
    let (lx, ly) = theme.light.direction();
    let ring = Color::rgb(168, 170, 174);
    let mut out = vec![
        contact_shadow(theme, c, 28.0, 25.0),
        Shape::Circle {
            center: Point::new(c.x, c.y + 2.0),
            radius: 27.0,
            fill: Some(Paint::solid(ring.darken(0.55))),
            stroke: None,
        },
        Shape::Circle {
            center: c,
            radius: 27.0,
            fill: Some(Paint::lit(
                c,
                27.0,
                (lx, ly),
                ring.lighten(0.22),
                ring.darken(0.34),
            )),
            stroke: Some(Stroke::new(ring.darken(0.55), 1.1)),
        },
        Shape::Circle {
            center: c,
            radius: 21.5,
            fill: None,
            stroke: Some(Stroke::new(Color::rgba(0, 0, 0, 110), 1.6)),
        },
    ];
    let pressed = comp.value > 0.5;
    let matte = color.mix(Color::rgb(128, 126, 124), 0.24);
    let base = if pressed { matte } else { matte.darken(0.32) };
    out.push(Shape::Circle {
        center: c,
        radius: 20.0,
        fill: Some(Paint::lit(
            c,
            20.0,
            (lx, ly),
            base.lighten(0.24),
            base.darken(0.34),
        )),
        stroke: Some(Stroke::new(base.darken(0.58), 1.1)),
    });
    let mid = theme.light.angle_deg + 90.0;
    out.push(Shape::Path {
        cmds: arc_path(c, 18.4, mid - 46.0, mid + 46.0),
        fill: None,
        stroke: Some(Stroke::new(
            Color::rgba(255, 255, 255, if pressed { 66 } else { 34 }),
            1.4,
        )),
    });
    // Símbolo power: arco de 38° a 322° (hueco arriba) + trazo vertical.
    let ink = Color::rgba(250, 247, 240, if pressed { 235 } else { 150 });
    out.push(Shape::Path {
        cmds: arc_path(Point::new(c.x, c.y + 1.5), 9.0, 38.0, 322.0),
        fill: None,
        stroke: Some(Stroke::new(ink, 2.3)),
    });
    out.push(Shape::Line {
        from: Point::new(c.x, c.y - 12.5),
        to: Point::new(c.x, c.y - 1.5),
        stroke: Stroke::new(ink, 2.3),
    });
    out.push(label(theme, cell, &comp.label));
    out
}

/// Slider fino de poli: ranura estrecha, escala de rayas cortas y
/// capuchón pequeño de color con línea blanca de índice.
fn slim(theme: &Theme, cell: Rect, value: f32, color: Color, out: &mut Vec<Shape>) {
    let cx = cell.center().x;
    let (top, bottom) = (cell.y + 16.0, cell.y + cell.h - 40.0);
    for i in 0..=10 {
        let y = top + (bottom - top) * i as f32 / 10.0;
        let major = i % 5 == 0;
        out.push(Shape::Line {
            from: Point::new(cx - if major { 13.0 } else { 10.0 }, y),
            to: Point::new(cx - 5.0, y),
            stroke: Stroke::new(theme.tick.with_alpha(if major { 220 } else { 140 }), 1.0),
        });
    }
    out.push(Shape::Rect {
        rect: Rect::new(cx - 1.8, top, 3.6, bottom - top),
        radius: 1.8,
        fill: Some(Paint::solid(Color::rgb(8, 8, 10))),
        stroke: Some(Stroke::new(theme.panel_edge, 0.8)),
    });
    let cy = bottom - value.clamp(0.0, 1.0) * (bottom - top);
    let cap = Rect::new(cx - 15.0, cy - 8.0, 30.0, 16.0);
    out.push(Shape::Ellipse {
        center: Point::new(cx, cy + 9.0),
        rx: 16.0,
        ry: 4.5,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 110))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect: Rect::new(cap.x, cap.y + 3.0, cap.w, cap.h),
        radius: 3.5,
        fill: Some(Paint::solid(color.darken(0.45))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect: cap,
        radius: 3.5,
        fill: Some(vgrad(
            cap.x,
            cap.y,
            cap.y + cap.h,
            vec![
                (0.0, color.lighten(0.32)),
                (0.5, color),
                (1.0, color.darken(0.25)),
            ],
        )),
        stroke: Some(Stroke::new(color.darken(0.55), 0.9)),
    });
    out.push(Shape::Line {
        from: Point::new(cap.x + 3.0, cy),
        to: Point::new(cap.x + cap.w - 3.0, cy),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 235), 2.0),
    });
}
