//! Geometría del cable: catenaria Bézier compartida por dibujo y gesto
//! (el hit-test mide contra la misma curva que se pinta).

use crate::display::{Point, Rect};
use crate::patchbay::PatchPort;

/// Centro en píxeles de un puerto dentro de la celda.
#[must_use]
pub fn port_point(cell: Rect, port: &PatchPort) -> Point {
    Point::new(cell.x + port.x * cell.w, cell.y + port.y * cell.h)
}

/// Controles cúbicos de la catenaria: el cable cuelga según su longitud,
/// como un cable real enchufado entre dos jacks.
#[must_use]
pub fn cable_controls(a: Point, b: Point) -> (Point, Point) {
    let dist = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
    let sag = (dist * 0.42).clamp(26.0, 190.0);
    let pull = (dist * 0.18).clamp(10.0, 70.0);
    (
        Point::new(a.x + pull * (b.x - a.x).signum(), a.y + sag),
        Point::new(b.x - pull * (b.x - a.x).signum(), b.y + sag),
    )
}

/// Punto de la cúbica de Bézier en `t` 0..=1.
#[must_use]
pub fn cubic_point(a: Point, c1: Point, c2: Point, b: Point, t: f32) -> Point {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    Point::new(
        w[0] * a.x + w[1] * c1.x + w[2] * c2.x + w[3] * b.x,
        w[0] * a.y + w[1] * c1.y + w[2] * c2.y + w[3] * b.y,
    )
}

/// Distancia de un punto a la curva del cable (muestreo fino).
#[must_use]
pub fn cable_distance(a: Point, b: Point, p: Point) -> f32 {
    let (c1, c2) = cable_controls(a, b);
    (0..=40)
        .map(|i| {
            let q = cubic_point(a, c1, c2, b, i as f32 / 40.0);
            ((q.x - p.x).powi(2) + (q.y - p.y).powi(2)).sqrt()
        })
        .fold(f32::MAX, f32::min)
}
