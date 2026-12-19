//! Faders y botón: ranura con escala, cap con volumen y línea de índice.

use crate::color::Color;
use crate::component::{Component, FaderModel};
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stroke, Texture};
use crate::draw_util::{contact_shadow, label, screw};
use crate::theme::Theme;

const BLACK: Color = Color::rgb(30, 29, 32);
const CAP_GRAY: Color = Color::rgb(178, 180, 184);

/// Dibuja un fader vertical en su celda.
#[must_use]
pub fn draw_fader(theme: &Theme, cell: Rect, comp: &Component, model: FaderModel) -> Vec<Shape> {
    let mut out = Vec::new();
    match model {
        FaderModel::PanelBank => bank(theme, cell, comp, &mut out),
        FaderModel::MixerConcave => single(theme, cell, comp.value, None, &mut out),
        FaderModel::ChunkyColor(color) => single(theme, cell, comp.value, Some(color), &mut out),
    }
    out.push(label(theme, cell, &comp.label));
    out
}

/// Ranura + escala lateral; devuelve (x centro, y arriba, y abajo).
fn slot(theme: &Theme, cx: f32, top: f32, bottom: f32, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect: Rect::new(cx - 3.0, top, 6.0, bottom - top),
        radius: 3.0,
        fill: Some(Paint::solid(Color::rgb(16, 15, 17))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    // Brillo del borde de la ranura hacia la luz.
    let (lx, _) = theme.light.direction();
    let edge_x = cx + if lx < 0.0 { -3.6 } else { 3.6 };
    out.push(Shape::Line {
        from: Point::new(edge_x, top + 2.0),
        to: Point::new(edge_x, bottom - 2.0),
        stroke: Stroke::new(Color::rgba(255, 255, 255, (70.0 * theme.relief) as u8), 1.1),
    });
    for i in 0..=10 {
        let y = top + (bottom - top) * i as f32 / 10.0;
        let major = i % 5 == 0;
        let len = if major { 11.0 } else { 7.0 };
        for side in [-1.0, 1.0] {
            out.push(Shape::Line {
                from: Point::new(cx + side * 8.0, y),
                to: Point::new(cx + side * (8.0 + len), y),
                stroke: Stroke::new(theme.tick, if major { 1.8 } else { 1.1 }),
            });
        }
    }
}

/// Cap cóncavo estriado o chunky con línea de color, centrado en (cx, cy).
fn cap(theme: &Theme, cx: f32, cy: f32, w: f32, color_line: Option<Color>, out: &mut Vec<Shape>) {
    let h = w * 0.62;
    out.push(contact_shadow(
        theme,
        Point::new(cx, cy + 2.0),
        w * 0.52,
        h * 0.5,
    ));
    let rect = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
    let (lx, ly) = theme.light.direction();
    match color_line {
        None => {
            // Cóncavo estriado gris con surco central.
            out.push(Shape::Rect {
                rect,
                radius: 5.0,
                fill: Some(Paint::Textured(Texture::Ribbed {
                    base: CAP_GRAY,
                    pitch: 3.4,
                })),
                stroke: Some(Stroke::new(CAP_GRAY.darken(0.55), 1.2)),
            });
            // Valle cóncavo: banda oscura central con luz en el borde bajo.
            out.push(Shape::Rect {
                rect: Rect::new(rect.x + 3.0, cy - h * 0.20, w - 6.0, h * 0.40),
                radius: 4.0,
                fill: Some(Paint::Linear {
                    from: Point::new(cx, cy - h * 0.20),
                    to: Point::new(cx, cy + h * 0.20),
                    stops: vec![
                        crate::display::Stop::new(0.0, CAP_GRAY.darken(0.38)),
                        crate::display::Stop::new(0.75, CAP_GRAY.darken(0.18)),
                        crate::display::Stop::new(1.0, CAP_GRAY.lighten(0.30)),
                    ],
                }),
                stroke: None,
            });
            out.push(Shape::Line {
                from: Point::new(rect.x + 4.0, cy),
                to: Point::new(rect.x + w - 4.0, cy),
                stroke: Stroke::new(Color::rgb(22, 22, 25), 2.6),
            });
        }
        Some(color) => {
            out.push(Shape::Rect {
                rect,
                radius: 6.0,
                fill: Some(Paint::lit(
                    Point::new(cx, cy),
                    w * 0.6,
                    (lx, ly),
                    BLACK.lighten(0.45),
                    BLACK.darken(0.4),
                )),
                stroke: Some(Stroke::new(BLACK.darken(0.65), 1.3)),
            });
            // Franja de color con luz y línea de índice blanca.
            out.push(Shape::Rect {
                rect: Rect::new(rect.x + 5.0, cy - h * 0.24, w - 10.0, h * 0.48),
                radius: 4.0,
                fill: Some(Paint::lit(
                    Point::new(cx, cy),
                    w * 0.5,
                    (lx, ly),
                    color.lighten(0.35),
                    color.darken(0.3),
                )),
                stroke: Some(Stroke::new(color.darken(0.5), 0.8)),
            });
            out.push(Shape::Line {
                from: Point::new(rect.x + 4.0, cy),
                to: Point::new(rect.x + w - 4.0, cy),
                stroke: Stroke::new(Color::rgb(245, 242, 235), 2.2),
            });
        }
    }
    // Brillo superior del cap.
    out.push(Shape::Line {
        from: Point::new(rect.x + 5.0, rect.y + 2.5),
        to: Point::new(rect.x + w - 5.0, rect.y + 2.5),
        stroke: Stroke::new(
            Color::rgba(255, 255, 255, (110.0 * theme.relief) as u8),
            1.6,
        ),
    });
}

fn single(theme: &Theme, cell: Rect, value: f32, color: Option<Color>, out: &mut Vec<Shape>) {
    let cx = cell.center().x;
    let top = cell.y + 22.0;
    let bottom = cell.y + cell.h - 44.0;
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
    // Placa del banco con tornillos y serigrafía F1-F4.
    let plate = Rect::new(cell.x + 4.0, cell.y + 6.0, cell.w - 8.0, cell.h - 34.0);
    out.push(Shape::Rect {
        rect: plate,
        radius: 8.0,
        fill: Some(Paint::Linear {
            from: Point::new(plate.x, plate.y),
            to: Point::new(plate.x, plate.y + plate.h),
            stops: vec![
                crate::display::Stop::new(0.0, theme.panel_top.lighten(0.10)),
                crate::display::Stop::new(1.0, theme.panel_bottom.lighten(0.04)),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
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
        let top = plate.y + 20.0;
        let bottom = plate.y + plate.h - 30.0;
        slot(theme, cx, top, bottom, out);
        let cy = bottom - v.clamp(0.0, 1.0) * (bottom - top);
        cap(theme, cx, cy, 34.0, None, out);
        out.push(Shape::Text {
            pos: Point::new(cx, plate.y + plate.h - 8.0),
            content: format!("F{}", i + 1),
            size: 10.5,
            color: theme.label_dim,
            anchor: Anchor::Middle,
            bold: true,
            letter_spacing: 1.0,
        });
    }
}

/// Botón redondo con cap de color y anillo.
#[must_use]
pub fn draw_button(theme: &Theme, cell: Rect, comp: &Component, color: Color) -> Vec<Shape> {
    let c = Point::new(cell.center().x, cell.y + 42.0);
    let mut out = vec![contact_shadow(theme, c, 28.0, 25.0)];
    out.extend(crate::draw_util::brushed_disc(
        theme,
        c,
        27.0,
        Color::rgb(190, 192, 196),
    ));
    let (lx, ly) = theme.light.direction();
    let pressed = comp.value > 0.5;
    let base = if pressed { color } else { color.darken(0.35) };
    out.push(Shape::Circle {
        center: c,
        radius: 20.0,
        fill: Some(Paint::lit(
            c,
            20.0,
            (lx, ly),
            base.lighten(0.45),
            base.darken(0.4),
        )),
        stroke: Some(Stroke::new(base.darken(0.6), 1.2)),
    });
    if pressed {
        out.push(Shape::Circle {
            center: Point::new(c.x + lx * 7.0, c.y + ly * 7.0),
            radius: 6.0,
            fill: Some(Paint::solid(Color::rgba(255, 255, 255, 120))),
            stroke: None,
        });
    }
    // Marca de encendido.
    out.push(Shape::Path {
        cmds: crate::display::arc_path(c, 11.0, -50.0, 50.0),
        fill: None,
        stroke: Some(Stroke::new(Color::rgba(255, 255, 255, 210), 2.4)),
    });
    out.push(Shape::Line {
        from: Point::new(c.x, c.y - 14.0),
        to: Point::new(c.x, c.y - 4.0),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 210), 2.4),
    });
    out.push(label(theme, cell, &comp.label));
    let _ = PathCmd::Close;
    out
}
