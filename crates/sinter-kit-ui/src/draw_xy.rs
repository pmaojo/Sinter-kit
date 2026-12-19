//! XY pad y slider horizontal.
use crate::color::Color;
use crate::component::Component;
use crate::display::{Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_pads::small_led;
use crate::draw_util::{contact_shadow, label};
use crate::theme::Theme;

/// Rect interior del XY pad, compartido con el gesto.
#[must_use]
pub fn xy_rect(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 12.0, cell.w - 28.0, cell.h - 48.0)
}

#[must_use]
pub fn draw_xy_pad(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let area = xy_rect(cell);
    let mut out = vec![contact_shadow(
        theme,
        area.center(),
        area.w / 2.0,
        area.h / 2.0,
    )];
    out.push(Shape::Rect {
        rect: area.inset(-5.0),
        radius: 12.0,
        fill: Some(Paint::solid(Color::rgb(10, 10, 10))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    });
    out.push(Shape::Rect {
        rect: area,
        radius: 9.0,
        fill: Some(Paint::Radial {
            center: area.center(),
            radius: area.w * 0.72,
            stops: vec![
                Stop::new(0.0, Color::rgb(40, 39, 38)),
                Stop::new(1.0, Color::rgb(18, 17, 17)),
            ],
        }),
        stroke: Some(Stroke::new(Color::rgb(0, 0, 0), 1.0)),
    });
    // Rejilla fina y ejes centrales algo más marcados.
    for i in 1..8 {
        let fx = area.x + area.w * i as f32 / 8.0;
        let fy = area.y + area.h * i as f32 / 8.0;
        let grid = Stroke::new(
            Color::rgba(255, 255, 255, if i == 4 { 40 } else { 17 }),
            1.0,
        );
        out.push(Shape::Line {
            from: Point::new(fx, area.y + 4.0),
            to: Point::new(fx, area.y + area.h - 4.0),
            stroke: grid,
        });
        out.push(Shape::Line {
            from: Point::new(area.x + 4.0, fy),
            to: Point::new(area.x + area.w - 4.0, fy),
            stroke: grid,
        });
    }
    let px = area.x + comp.value.clamp(0.0, 1.0) * area.w;
    let py = area.y + (1.0 - comp.value_r.clamp(0.0, 1.0)) * area.h;
    let cross = Stroke::new(theme.accent.with_alpha(105), 1.0);
    out.push(Shape::Line {
        from: Point::new(px, area.y + 3.0),
        to: Point::new(px, area.y + area.h - 3.0),
        stroke: cross,
    });
    out.push(Shape::Line {
        from: Point::new(area.x + 3.0, py),
        to: Point::new(area.x + area.w - 3.0, py),
        stroke: cross,
    });
    // Cursor: punto con anillo y glow contenido.
    let pc = Point::new(px, py);
    out.push(Shape::Circle {
        center: pc,
        radius: 17.0,
        stroke: None,
        fill: Some(Paint::Radial {
            center: pc,
            radius: 17.0,
            stops: vec![
                Stop::new(0.0, theme.accent.with_alpha(52)),
                Stop::new(1.0, theme.accent.with_alpha(0)),
            ],
        }),
    });
    out.push(Shape::Circle {
        center: pc,
        radius: 10.5,
        fill: None,
        stroke: Some(Stroke::new(theme.accent.with_alpha(190), 1.6)),
    });
    out.extend(small_led(theme, pc, 6.5, theme.accent, 0.95));
    out.push(label(theme, cell, &comp.label));
    out
}

#[must_use]
pub fn draw_hslider(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let track = Rect::new(cell.x + 18.0, cell.y + 34.0, cell.w - 36.0, 10.0);
    let mut out = Vec::new();
    // Ranura con escala.
    out.push(Shape::Rect {
        rect: track,
        radius: 5.0,
        fill: Some(Paint::Linear {
            from: Point::new(track.x, track.y),
            to: Point::new(track.x, track.y + track.h),
            stops: vec![
                Stop::new(0.0, Color::rgb(4, 4, 4)),
                Stop::new(0.55, Color::rgb(14, 13, 12)),
                Stop::new(1.0, Color::rgb(30, 28, 26)),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
    out.push(Shape::Line {
        from: Point::new(track.x + 4.0, track.y + track.h + 1.2),
        to: Point::new(track.x + track.w - 4.0, track.y + track.h + 1.2),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 55), 1.1),
    });
    for i in 0..=10 {
        let x = track.x + track.w * i as f32 / 10.0;
        let major = i % 5 == 0;
        out.push(Shape::Line {
            from: Point::new(x, track.y - if major { 9.0 } else { 6.0 }),
            to: Point::new(x, track.y - 2.0),
            stroke: Stroke::new(theme.tick, if major { 1.8 } else { 1.1 }),
        });
    }
    // Relleno de valor y cap estriado.
    let vx = track.x + comp.value.clamp(0.0, 1.0) * track.w;
    out.push(Shape::Rect {
        rect: Rect::new(
            track.x + 1.0,
            track.y + 3.0,
            (vx - track.x - 1.0).max(0.0),
            4.0,
        ),
        radius: 2.0,
        fill: Some(Paint::Linear {
            from: Point::new(track.x, track.y),
            to: Point::new(track.x, track.y + track.h),
            stops: vec![
                Stop::new(0.0, theme.accent.lighten(0.22)),
                Stop::new(1.0, theme.accent.darken(0.25)),
            ],
        }),
        stroke: None,
    });
    let cap = Rect::new(vx - 11.0, track.y - 12.0, 22.0, 34.0);
    out.push(contact_shadow(theme, cap.center(), 16.0, 20.0));
    let base = Color::rgb(120, 118, 114);
    out.push(Shape::Rect {
        rect: cap,
        radius: 5.0,
        fill: Some(Paint::lit(
            cap.center(),
            20.0,
            theme.light.direction(),
            base.lighten(0.35),
            base.darken(0.42),
        )),
        stroke: Some(Stroke::new(base.darken(0.65), 1.1)),
    });
    // Canto del thumb: luz arriba/izquierda, sombra abajo.
    out.push(Shape::Line {
        from: Point::new(cap.x + 4.0, cap.y + 1.6),
        to: Point::new(cap.x + cap.w - 4.0, cap.y + 1.6),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 150), 1.5),
    });
    out.push(Shape::Line {
        from: Point::new(cap.x + 4.0, cap.y + cap.h - 1.6),
        to: Point::new(cap.x + cap.w - 4.0, cap.y + cap.h - 1.6),
        stroke: Stroke::new(Color::rgba(0, 0, 0, 140), 1.5),
    });
    for i in [-7.5f32, -4.5, 4.5, 7.5] {
        out.push(Shape::Line {
            from: Point::new(vx + i, cap.y + 6.0),
            to: Point::new(vx + i, cap.y + cap.h - 6.0),
            stroke: Stroke::new(Color::rgba(0, 0, 0, 80), 1.3),
        });
    }
    out.push(Shape::Line {
        from: Point::new(vx, cap.y + 3.0),
        to: Point::new(vx, cap.y + cap.h - 3.0),
        stroke: Stroke::new(theme.accent, 2.4),
    });
    out.push(label(theme, cell, &comp.label));
    out
}
