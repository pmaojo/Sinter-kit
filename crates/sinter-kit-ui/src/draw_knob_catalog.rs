//! Familias de knob de pedal/amplificador, dibujadas desde cero como
//! vector con la luz fija del tema y textura procedural fina.

use crate::color::Color;
use crate::display::{Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_knob::{alu_disc, center_of, indicator, sheen, ALU, BLACK, INK, WHITE_LINE};
use crate::draw_util::{contact_shadow, tick_ring};
use crate::theme::Theme;

/// Silueta polar cerrada que rota con el valor.
pub(crate) fn profile(c: Point, angle: f32, dy: f32, radius: impl Fn(f32) -> f32) -> Vec<PathCmd> {
    let mut cmds = Vec::new();
    for i in 0..=180 {
        let t = i as f32 * 2.0;
        let p = Point::polar(c, radius(t), angle + t);
        let p = Point::new(p.x, p.y + dy);
        cmds.push(if i == 0 {
            PathCmd::Move(p)
        } else {
            PathCmd::Line(p)
        });
    }
    cmds.push(PathCmd::Close);
    cmds
}

/// Cuerpo facetado: pared desplazada, cara superior inset y aristas
/// sombreadas según la luz fija (no giran con el brillo, sí la forma).
pub(crate) fn faceted(
    theme: &Theme,
    c: Point,
    angle: f32,
    r: f32,
    lobes: f32,
    depth: f32,
    base: Color,
) -> Vec<Shape> {
    let radius = |t: f32| {
        let s = (lobes * t.to_radians()).cos();
        r - depth * 0.5 + depth * 0.5 * s.signum() * s.abs().powf(0.36)
    };
    let (lx, ly) = theme.light.direction();
    let mut out = vec![
        Shape::Path {
            cmds: profile(c, angle, 3.0, radius),
            fill: Some(Paint::solid(base.darken(0.58))),
            stroke: Some(Stroke::new(base.darken(0.68), 1.0)),
        },
        Shape::Path {
            cmds: profile(c, angle, 0.0, radius),
            fill: Some(Paint::lit(
                c,
                r,
                (lx, ly),
                base.lighten(0.24),
                base.darken(0.40),
            )),
            stroke: Some(Stroke::new(base.darken(0.66), 1.1)),
        },
    ];
    // Arista en cada valle: sombra o filo según mire a la luz.
    let mid = theme.light.angle_deg + 90.0;
    let n = lobes as usize;
    for k in 0..n {
        let a = angle + (k as f32 + 0.5) * 360.0 / lobes;
        let facing = 0.5 + 0.5 * (a - mid).to_radians().cos();
        let color = if facing > 0.55 {
            Color::rgba(255, 250, 240, (10.0 + 34.0 * facing) as u8)
        } else {
            Color::rgba(0, 0, 0, (16.0 + 30.0 * (1.0 - facing)) as u8)
        };
        out.push(Shape::Line {
            from: Point::polar(c, r * 0.52, a),
            to: Point::polar(c, r - depth - 1.0, a),
            stroke: Stroke::new(color, 1.6),
        });
    }
    // Cara superior: misma silueta al 80 %, mate.
    out.push(Shape::Path {
        cmds: profile(c, angle, -1.2, |t| radius(t) * 0.80),
        fill: Some(Paint::lit(
            c,
            r,
            (lx, ly),
            base.lighten(0.16),
            base.darken(0.30),
        )),
        stroke: Some(Stroke::new(base.darken(0.52), 0.9)),
    });
    out.push(sheen(theme, c, r * 0.74, 44, 1.4));
    out
}

/// Pared estriada fina: estrías radiales de bajo contraste en el borde.
pub(crate) fn ribbed_wall(
    theme: &Theme,
    c: Point,
    r: f32,
    base: Color,
    count: usize,
    rib: f32,
) -> Vec<Shape> {
    let (lx, ly) = theme.light.direction();
    let mut out = vec![
        Shape::Circle {
            center: Point::new(c.x, c.y + 2.4),
            radius: r,
            fill: Some(Paint::solid(base.darken(0.58))),
            stroke: None,
        },
        Shape::Circle {
            center: c,
            radius: r,
            fill: Some(Paint::lit(
                c,
                r,
                (lx, ly),
                base.lighten(0.22),
                base.darken(0.44),
            )),
            stroke: Some(Stroke::new(base.darken(0.64), 1.1)),
        },
    ];
    let mid = theme.light.angle_deg + 90.0;
    for i in 0..count {
        let a = i as f32 * 360.0 / count as f32;
        let facing = 0.5 + 0.5 * (a - mid).to_radians().cos();
        let color = if i % 2 == 0 {
            Color::rgba(255, 255, 255, (5.0 + 20.0 * facing) as u8)
        } else {
            Color::rgba(0, 0, 0, (14.0 + 26.0 * (1.0 - facing)) as u8)
        };
        out.push(Shape::Line {
            from: Point::polar(c, r - rib, a),
            to: Point::polar(c, r - 0.6, a),
            stroke: Stroke::new(color, 1.05),
        });
    }
    out
}

/// Línea que baja por el lateral: tramo radial y caída en el borde.
pub(crate) fn side_line(
    c: Point,
    angle: f32,
    r0: f32,
    r1: f32,
    color: Color,
    w: f32,
) -> Vec<Shape> {
    let rim = Point::polar(c, r1, angle);
    vec![
        indicator(c, r0, r1, angle, color, w),
        Shape::Line {
            from: rim,
            to: Point::new(rim.x, rim.y + 4.6),
            stroke: Stroke::new(color, w),
        },
    ]
}

pub(crate) fn faceted_skirt(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 58.0);
    out.push(contact_shadow(theme, c, 46.0, 42.0));
    // Falda circular baja bajo el cuerpo facetado.
    out.push(Shape::Circle {
        center: Point::new(c.x, c.y + 2.6),
        radius: 44.0,
        fill: Some(Paint::solid(BLACK.darken(0.55))),
        stroke: None,
    });
    let (lx, ly) = theme.light.direction();
    out.push(Shape::Circle {
        center: c,
        radius: 44.0,
        fill: Some(Paint::lit(
            c,
            44.0,
            (lx, ly),
            BLACK.lighten(0.26),
            BLACK.darken(0.42),
        )),
        stroke: Some(Stroke::new(BLACK.darken(0.66), 1.1)),
    });
    out.push(sheen(theme, c, 42.4, 40, 1.4));
    out.extend(faceted(theme, c, angle, 35.0, 6.0, 5.5, BLACK));
    out.push(indicator(c, 5.0, 29.0, angle, WHITE_LINE, 2.4));
}

pub(crate) fn faceted_alu_top(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.push(contact_shadow(theme, c, 42.0, 38.0));
    out.extend(faceted(theme, c, angle, 37.0, 6.0, 6.5, BLACK));
    out.extend(alu_disc(theme, c, 20.0, ALU.darken(0.08)));
    out.push(indicator(c, 4.0, 17.5, angle, INK, 2.2));
    // La línea continúa blanca bajando por el lateral facetado.
    out.extend(side_line(c, angle, 20.5, 35.5, WHITE_LINE, 3.0));
}

pub(crate) fn wedge_pointer(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 46.0, 5));
    out.push(contact_shadow(theme, c, 42.0, 38.0));
    let (lx, ly) = theme.light.direction();
    // Cuña ancha: punta en el valor, lomos que caen a una base redonda.
    let radius = |t: f32| {
        let d = t.to_radians().cos();
        29.0 + 14.5 * d.max(0.0).powf(2.7)
    };
    out.push(Shape::Path {
        cmds: profile(c, angle, 3.0, radius),
        fill: Some(Paint::solid(BLACK.darken(0.58))),
        stroke: Some(Stroke::new(BLACK.darken(0.68), 1.0)),
    });
    out.push(Shape::Path {
        cmds: profile(c, angle, 0.0, radius),
        fill: Some(Paint::lit(
            c,
            42.0,
            (lx, ly),
            BLACK.lighten(0.30),
            BLACK.darken(0.42),
        )),
        stroke: Some(Stroke::new(BLACK.darken(0.66), 1.1)),
    });
    out.push(Shape::Path {
        cmds: profile(c, angle, -1.4, |t| radius(t) * 0.82),
        fill: Some(Paint::lit(
            c,
            42.0,
            (lx, ly),
            BLACK.lighten(0.22),
            BLACK.darken(0.32),
        )),
        stroke: Some(Stroke::new(BLACK.darken(0.54), 0.9)),
    });
    // Cresta central y línea blanca hacia la punta.
    out.push(indicator(
        c,
        2.0,
        34.0,
        angle,
        Color::rgba(255, 255, 255, 40),
        3.4,
    ));
    out.push(indicator(c, 14.0, 37.5, angle, WHITE_LINE, 2.6));
}

pub(crate) fn fine_ribbed(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 44.0, 5));
    out.push(contact_shadow(theme, c, 40.0, 36.0));
    out.extend(ribbed_wall(
        theme,
        c,
        36.0,
        theme.knob_body.unwrap_or(BLACK),
        72,
        6.5,
    ));
    let (lx, ly) = theme.light.direction();
    out.push(Shape::Circle {
        center: c,
        radius: 29.5,
        fill: Some(Paint::lit(
            c,
            29.5,
            (lx, ly),
            theme.knob_body.unwrap_or(BLACK).lighten(0.20),
            theme.knob_body.unwrap_or(BLACK).darken(0.34),
        )),
        stroke: Some(Stroke::new(
            theme.knob_body.unwrap_or(BLACK).darken(0.56),
            0.9,
        )),
    });
    out.push(sheen(theme, c, 28.0, 42, 1.3));
    out.push(indicator(c, 6.0, 26.5, angle, WHITE_LINE, 2.2));
}
