//! Knob estrella de baquelita y mini con cap de color.
use crate::color::Color;
use crate::display::{Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_knob::{
    center_of, indicator, knurled_body, sheen, BAKELITE, BLACK, INK, WHITE_LINE,
};
use crate::draw_util::{contact_shadow, tick_ring};
use crate::theme::Theme;

/// Radio del perfil estrellado: lóbulos con cresta plana y valle estrecho.
fn star_radius(t_deg: f32) -> f32 {
    let s = (7.0 * t_deg.to_radians()).cos();
    40.0 + 6.2 * s.signum() * s.abs().powf(1.45)
}

pub(crate) fn star(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 64.0);
    out.extend(tick_ring(theme, c, 56.0, 5));
    out.push(contact_shadow(theme, c, 52.0, 47.0));
    let (lx, ly) = theme.light.direction();
    // Cuerpo de 7 lóbulos definidos, baquelita mate, sin plato base:
    // la pared es la misma silueta desplazada hacia abajo.
    let profile = |dy: f32| {
        let mut cmds = Vec::new();
        for i in 0..=210 {
            let t = i as f32 / 210.0 * 360.0;
            let p = Point::polar(c, star_radius(t), angle + t);
            let p = Point::new(p.x, p.y + dy);
            cmds.push(if i == 0 {
                PathCmd::Move(p)
            } else {
                PathCmd::Line(p)
            });
        }
        cmds.push(PathCmd::Close);
        cmds
    };
    out.push(Shape::Path {
        cmds: profile(2.6),
        fill: Some(Paint::solid(BAKELITE.darken(0.58))),
        stroke: Some(Stroke::new(BAKELITE.darken(0.7), 1.0)),
    });
    out.push(Shape::Path {
        cmds: profile(0.0),
        fill: Some(Paint::lit(
            c,
            46.0,
            (lx, ly),
            BAKELITE.lighten(0.22),
            BAKELITE.darken(0.38),
        )),
        stroke: Some(Stroke::new(BAKELITE.darken(0.68), 1.2)),
    });
    // Sombra en cada valle y filo en cada cresta, según la luz fija.
    let mid = theme.light.angle_deg + 90.0;
    for k in 0..7 {
        {
            let (off, r0, r1, w) = (180.0 / 7.0, 25.0, 33.5, 2.0);
            let a = angle + k as f32 * 360.0 / 7.0 + off;
            let facing = 0.5 + 0.5 * (a - mid).to_radians().cos();
            let color = if off > 0.0 {
                Color::rgba(0, 0, 0, (18.0 + 26.0 * (1.0 - facing)) as u8)
            } else {
                Color::rgba(255, 244, 230, (8.0 + 30.0 * facing) as u8)
            };
            out.push(Shape::Line {
                from: Point::polar(c, r0, a),
                to: Point::polar(c, r1, a),
                stroke: Stroke::new(color, w),
            });
        }
    }
    // Cubo central mate y línea blanca fina hasta la cresta.
    out.push(Shape::Circle {
        center: c,
        radius: 13.0,
        fill: Some(Paint::lit(
            c,
            13.0,
            (lx, ly),
            BAKELITE.lighten(0.20),
            BAKELITE.darken(0.34),
        )),
        stroke: Some(Stroke::new(BAKELITE.darken(0.6), 1.0)),
    });
    out.push(sheen(theme, c, 11.8, 46, 1.3));
    out.push(indicator(
        c,
        6.0,
        42.5,
        angle,
        WHITE_LINE.with_alpha(235),
        2.1,
    ));
    out.push(Shape::Circle {
        center: c,
        radius: 2.4,
        fill: Some(Paint::solid(BAKELITE.darken(0.45))),
        stroke: None,
    });
}

pub(crate) fn mini(theme: &Theme, cell: Rect, angle: f32, color: Color, out: &mut Vec<Shape>) {
    let c = center_of(cell, 42.0);
    out.extend(tick_ring(theme, c, 30.0, 10));
    out.push(contact_shadow(theme, c, 27.0, 24.0));
    out.extend(knurled_body(theme, c, 24.0, BLACK));
    // Plástico mate: color desaturado hacia gris, luz contenida.
    let matte = color.mix(Color::rgb(128, 126, 124), 0.42).darken(0.07);
    let (lx, ly) = theme.light.direction();
    out.push(Shape::Circle {
        center: Point::new(c.x, c.y + 1.2),
        radius: 15.0,
        fill: Some(Paint::solid(matte.darken(0.5))),
        stroke: None,
    });
    out.push(Shape::Circle {
        center: c,
        radius: 15.0,
        fill: Some(Paint::lit(
            c,
            15.0,
            (lx, ly),
            matte.lighten(0.14),
            matte.darken(0.30),
        )),
        stroke: Some(Stroke::new(matte.darken(0.55), 1.0)),
    });
    out.push(Shape::Circle {
        center: c,
        radius: 11.8,
        fill: Some(Paint::lit(
            c,
            11.8,
            (lx, ly),
            matte.lighten(0.10),
            matte.darken(0.16),
        )),
        stroke: Some(Stroke::new(matte.darken(0.38), 0.8)),
    });
    out.push(sheen(theme, c, 13.8, 52, 1.3));
    let lum = 0.3 * f32::from(color.r) + 0.59 * f32::from(color.g) + 0.11 * f32::from(color.b);
    let line = if lum > 175.0 {
        INK
    } else {
        WHITE_LINE.with_alpha(238)
    };
    out.push(indicator(c, 3.0, 12.8, angle, line, 2.0));
}
