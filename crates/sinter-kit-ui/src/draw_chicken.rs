//! Chicken-head clásico: falda circular mate y aleta puntero encima.
//!
//! Visto desde el panel, un chicken-head real no es una hoja: es una
//! base redonda (la falda) con una cresta alta que la cruza y acaba en
//! pico sobre el borde. Sin falda pierde masa frente a los demás knobs;
//! con disco brillante y óvalo central se lee como un ojo. El punto
//! medio: falda mate de diámetro comparable al moleteado, cresta
//! estrecha con dos caras según la luz y línea blanca hasta el pico.

use crate::color::Color;
use crate::display::{Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_util::{contact_shadow, specular_arc, tick_ring};
use crate::theme::Theme;

use crate::draw_knob::{center_of, indicator, BLACK, WHITE_LINE};

pub(crate) fn chicken_head(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 46.0, 10));
    out.push(contact_shadow(theme, c, 38.0, 34.0));
    let (lx, ly) = theme.light.direction();
    // Pared de la falda: mismo círculo desplazado hacia abajo.
    out.push(Shape::Circle {
        center: Point::new(c.x, c.y + 3.0),
        radius: 34.0,
        fill: Some(Paint::solid(BLACK.darken(0.55))),
        stroke: Some(Stroke::new(BLACK.darken(0.75), 1.0)),
    });
    // Falda mate: luz suave, sin brillo de disco pulido.
    out.push(Shape::Circle {
        center: c,
        radius: 34.0,
        fill: Some(Paint::lit(
            c,
            34.0,
            (lx, ly),
            BLACK.lighten(0.16),
            BLACK.darken(0.45),
        )),
        stroke: Some(Stroke::new(BLACK.darken(0.7), 1.2)),
    });
    out.push(specular_arc(theme, c, 32.8, 1.3));
    // Bisel interior donde nace la cresta.
    out.push(Shape::Circle {
        center: c,
        radius: 29.0,
        fill: None,
        stroke: Some(Stroke::new(BLACK.darken(0.35), 1.0)),
    });

    let a = angle.to_radians();
    let (ux, uy) = (a.sin(), -a.cos());
    let (vx, vy) = (a.cos(), a.sin());
    let p = |along: f32, side: f32| {
        Point::new(c.x + ux * along + vx * side, c.y + uy * along + vy * side)
    };
    // La cresta: cuña estrecha que cruza la falda, ancha y baja detrás
    // del eje, afilándose hasta el pico que sobresale del borde.
    let fin = |dy: f32| {
        let q = |along: f32, side: f32| {
            let pt = p(along, side);
            Point::new(pt.x, pt.y + dy)
        };
        vec![
            PathCmd::Move(q(40.0, 0.0)),
            PathCmd::Cubic(q(34.0, 6.5), q(24.0, 10.5), q(8.0, 11.5)),
            PathCmd::Cubic(q(-10.0, 11.5), q(-24.0, 10.0), q(-28.0, 4.0)),
            PathCmd::Cubic(q(-29.5, 1.5), q(-29.5, -1.5), q(-28.0, -4.0)),
            PathCmd::Cubic(q(-24.0, -10.0), q(-10.0, -11.5), q(8.0, -11.5)),
            PathCmd::Cubic(q(24.0, -10.5), q(34.0, -6.5), q(40.0, 0.0)),
            PathCmd::Close,
        ]
    };
    // Pared lateral de la cresta: la silueta desplazada da la altura.
    out.push(Shape::Path {
        cmds: fin(2.5),
        fill: Some(Paint::solid(BLACK.darken(0.55))),
        stroke: Some(Stroke::new(BLACK.darken(0.75), 1.0)),
    });
    out.push(Shape::Path {
        cmds: fin(0.0),
        fill: Some(Paint::lit(
            c,
            38.0,
            (lx, ly),
            BLACK.lighten(0.3),
            BLACK.darken(0.4),
        )),
        stroke: Some(Stroke::new(BLACK.darken(0.7), 1.1)),
    });
    // Dos caras de la cresta: cada una aclara según cuánto mira a la
    // luz fija del panel, de forma continua. Antes el tono saltaba de
    // golpe al cruzar la perpendicular a la luz (las caras se
    // intercambiaban claro/oscuro en un grado) y el cutoff parecía
    // cambiar de sombreado de forma loca al girar.
    for side in [1.0_f32, -1.0] {
        let tone = BLACK.lighten(face_lighten(side, vx, vy, lx, ly));
        out.push(Shape::Path {
            cmds: vec![
                PathCmd::Move(p(38.0, 0.0)),
                PathCmd::Cubic(p(28.0, 4.0 * side), p(14.0, 7.5 * side), p(0.0, 8.5 * side)),
                PathCmd::Cubic(p(-14.0, 7.0 * side), p(-23.0, 5.0 * side), p(-25.0, 0.0)),
                PathCmd::Close,
            ],
            fill: Some(Paint::lit(c, 36.0, (lx, ly), tone, BLACK.darken(0.3))),
            stroke: None,
        });
    }
    // Filo superior estrecho, afilado hacia el pico.
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(p(38.5, 0.0)),
            PathCmd::Cubic(p(26.0, 1.8), p(10.0, 2.4), p(-4.0, 2.3)),
            PathCmd::Cubic(p(-14.0, 2.1), p(-21.0, 1.2), p(-23.0, 0.0)),
            PathCmd::Cubic(p(-21.0, -1.2), p(-14.0, -2.1), p(-4.0, -2.3)),
            PathCmd::Cubic(p(10.0, -2.4), p(26.0, -1.8), p(38.5, 0.0)),
            PathCmd::Close,
        ],
        fill: Some(Paint::lit(
            c,
            36.0,
            (lx, ly),
            BLACK.lighten(0.46),
            BLACK.darken(0.18),
        )),
        stroke: None,
    });
    // Brillo en ambos bordes de la cresta, con alfa según cuánto mira
    // cada uno a la luz: aparece y se apaga sin saltar de lado.
    for side in [1.0_f32, -1.0] {
        let facing = (side * (vx * lx + vy * ly)).clamp(0.0, 1.0);
        if facing <= 0.01 {
            continue;
        }
        out.push(Shape::Path {
            cmds: vec![
                PathCmd::Move(p(36.0, 2.0 * side)),
                PathCmd::Cubic(
                    p(26.0, 8.0 * side),
                    p(12.0, 12.0 * side),
                    p(0.0, 12.5 * side),
                ),
            ],
            fill: None,
            stroke: Some(Stroke::new(
                Color::rgba(255, 255, 255, (60.0 * facing) as u8),
                1.5,
            )),
        });
    }
    // Línea blanca grabada sobre el filo, del eje casi al pico. Sin
    // tornillo central: con la cresta basta y no vuelve el ojo.
    out.push(indicator(c, 5.0, 37.0, angle, WHITE_LINE, 2.0));
}

/// Cuánto aclara una cara de la cresta: 0.08 mirando lejos de la luz,
/// 0.34 mirando de frente, continuo en el ángulo del knob. La normal
/// de la cara es `side` veces el eje lateral `(vx, vy)`; su producto
/// con la luz fija del panel da el coseno de incidencia.
fn face_lighten(side: f32, vx: f32, vy: f32, lx: f32, ly: f32) -> f32 {
    let facing = side * (vx * lx + vy * ly);
    let illum = 0.5 + 0.5 * facing.clamp(-1.0, 1.0);
    // Suavizado cúbico: sin quiebro al pasar por la perpendicular.
    let smooth = illum * illum * (3.0 - 2.0 * illum);
    0.08 + 0.26 * smooth
}

#[cfg(test)]
mod tests {
    use super::face_lighten;

    #[test]
    fn face_shading_is_continuous_while_turning() {
        // Luz fija típica del tema classic (arriba a la izquierda).
        let (lx, ly) = (-0.57_f32, -0.82_f32);
        for side in [1.0_f32, -1.0] {
            let mut prev: Option<f32> = None;
            for i in 0..=1080 {
                let a = (-135.0 + 270.0 * i as f32 / 1080.0).to_radians();
                let (vx, vy) = (a.cos(), a.sin());
                let tone = face_lighten(side, vx, vy, lx, ly);
                if let Some(p) = prev {
                    assert!(
                        (tone - p).abs() < 0.002,
                        "salto de tono {p} -> {tone} en paso {i} (side {side})"
                    );
                }
                prev = Some(tone);
            }
        }
    }

    #[test]
    fn face_facing_light_is_brighter() {
        // Cresta vertical (ángulo 0): eje lateral (1, 0); luz a la
        // derecha ilumina la cara +1 y oscurece la -1.
        let bright = face_lighten(1.0, 1.0, 0.0, 1.0, 0.0);
        let dark = face_lighten(-1.0, 1.0, 0.0, 1.0, 0.0);
        assert!(bright > 0.33 && dark < 0.09, "{bright} {dark}");
        // Perpendicular a la luz: ambas caras iguales, sin salto.
        let a = face_lighten(1.0, 0.0, 1.0, 1.0, 0.0);
        let b = face_lighten(-1.0, 0.0, 1.0, 1.0, 0.0);
        assert!((a - b).abs() < 1e-6);
    }
}
