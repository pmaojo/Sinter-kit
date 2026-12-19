//! Muestreo de `Paint` por píxel en coordenadas de panel: gradientes y
//! texturas procedurales (moleteado, estrías, cepillado, papel).
//!
//! Sin trigonometría ni asignaciones: onda triangular y hash entero
//! determinista, apto para no_std. La amplitud de la textura se atenúa
//! cuando el paso cae por debajo de ~3 px de pantalla: a esa escala el
//! patrón solo haría moiré, así que se funde hacia el color base
//! (aproximación declarada de antialiasing de textura).

use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Paint, Stop, Texture};

/// Color de `paint` en el punto de panel `(x, y)`; `scale` es px de
/// pantalla por unidad de panel (para atenuar texturas sub-píxel).
fn sample_stops(stops: &[Stop], t: f32) -> Color {
    if stops.is_empty() {
        return Color::rgb(0, 0, 0);
    }
    for w in stops.windows(2) {
        if t <= w[1].at {
            let span = (w[1].at - w[0].at).max(f32::EPSILON);
            return w[0]
                .color
                .mix(w[1].color, ((t - w[0].at) / span).clamp(0.0, 1.0));
        }
    }
    stops[stops.len() - 1].color
}

/// Onda triangular 0..=0.5: distancia a la línea entera más cercana.
fn tri(v: f32) -> f32 {
    let f = v - v.floor();
    f.min(1.0 - f)
}

/// Hash entero determinista de una celda: 0..1, sin estado.
fn hash(x: i32, y: i32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(0x9e37_79b1)
        .wrapping_add((y as u32).wrapping_mul(0x85eb_ca6b));
    n ^= n >> 13;
    n = n.wrapping_mul(0xc2b2_ae35);
    n ^= n >> 16;
    (n >> 8) as f32 / 16_777_216.0
}

/// Aplica un factor de luz -1..=1 conservando el alfa.
fn shade(base: Color, f: f32) -> Color {
    let c = if f >= 0.0 {
        base.lighten(f.min(1.0))
    } else {
        base.darken((-f).min(1.0))
    };
    c.with_alpha(base.a)
}

fn texture_at(tex: Texture, x: f32, y: f32, scale: f32) -> Color {
    match tex {
        Texture::Knurl { base, pitch } => {
            let p = pitch.max(0.5);
            // Rombos: surcos donde cualquiera de las dos familias
            // diagonales cruza una línea entera, puntas en el centro.
            let a = tri((x + y) / p);
            let b = tri((x - y) / p);
            let f = (a.min(b) * 2.0 - 1.0) * 0.30 + (a - b) * 0.22;
            shade(base, f * fade(p * scale))
        }
        Texture::Ribbed { base, pitch } => {
            let p = pitch.max(0.5);
            // Diente de sierra vertical: arista clara arriba, valle
            // oscuro abajo, como el patrón SVG del kit.
            let ph = (y / p).fract().abs();
            shade(base, (0.5 - ph) * 0.62 * fade(p * scale))
        }
        Texture::Brushed { base } => {
            // La display list no lleva centro, así que no puede ser
            // concéntrico (al SVG le pasa igual): vetas horizontales
            // largas con grano fino encima.
            let streak = hash((x / 24.0).floor() as i32, y.floor() as i32) - 0.5;
            let grain = hash(x.floor() as i32, y.floor() as i32) - 0.5;
            shade(base, (streak * 0.30 + grain * 0.09) * fade(scale * 2.0))
        }
        Texture::Paper { base } => {
            let h = hash(x.floor() as i32, y.floor() as i32);
            let f = if h > 0.985 {
                -0.38 // mota oscura
            } else if h < 0.015 {
                0.30 // mota clara
            } else {
                (h - 0.5) * 0.13
            };
            shade(base, f * fade(scale * 2.0))
        }
    }
}

/// 0 si el rasgo mide <1 px de pantalla, 1 si mide >=3 px.
fn fade(feature_px: f32) -> f32 {
    ((feature_px - 1.0) / 2.0).clamp(0.0, 1.0)
}

/// `Paint` con los invariantes por shape precalculados (dirección del
/// gradiente, inversos): el bucle por píxel no repite divisiones.
pub enum Prepared<'a> {
    Solid(Color),
    Textured(Texture),
    Linear {
        from: (f32, f32),
        d: (f32, f32),
        inv_len2: f32,
        stops: &'a [Stop],
    },
    Radial {
        center: (f32, f32),
        inv_radius: f32,
        stops: &'a [Stop],
    },
}

impl<'a> Prepared<'a> {
    pub fn new(paint: &'a Paint) -> Self {
        match paint {
            Paint::Solid(c) => Prepared::Solid(*c),
            Paint::Textured(t) => Prepared::Textured(*t),
            Paint::Linear { from, to, stops } => {
                let d = (to.x - from.x, to.y - from.y);
                let len2 = d.0 * d.0 + d.1 * d.1;
                Prepared::Linear {
                    from: (from.x, from.y),
                    d,
                    inv_len2: if len2 > 0.0 { 1.0 / len2 } else { 0.0 },
                    stops,
                }
            }
            Paint::Radial {
                center,
                radius,
                stops,
            } => Prepared::Radial {
                center: (center.x, center.y),
                inv_radius: 1.0 / radius.max(1.0),
                stops,
            },
        }
    }

    pub fn at(&self, x: f32, y: f32, scale: f32) -> Color {
        match self {
            Prepared::Solid(c) => *c,
            Prepared::Textured(t) => texture_at(*t, x, y, scale),
            Prepared::Linear {
                from,
                d,
                inv_len2,
                stops,
            } => {
                let t = (((x - from.0) * d.0 + (y - from.1) * d.1) * inv_len2).clamp(0.0, 1.0);
                sample_stops(stops, t)
            }
            Prepared::Radial {
                center,
                inv_radius,
                stops,
            } => {
                let d = ((x - center.0).powi(2) + (y - center.1).powi(2)).sqrt();
                sample_stops(stops, (d * inv_radius).clamp(0.0, 1.0))
            }
        }
    }
}
