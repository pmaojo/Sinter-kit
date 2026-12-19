//! Pintura de la display list → shader tiny-skia: sólido,
//! gradientes y texturas procedurales aproximadas con patrón.

use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Paint as UiPaint, Texture};
use tiny_skia::{
    GradientStop, LinearGradient, Paint, Pixmap, Point, RadialGradient, SpreadMode, Transform,
};

pub(super) fn ts_color(c: Color) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.r, c.g, c.b, c.a)
}

pub(super) fn paint(ui: &UiPaint) -> Paint<'static> {
    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    paint.shader = match ui {
        UiPaint::Solid(c) => tiny_skia::Shader::SolidColor(ts_color(*c)),
        UiPaint::Linear { from, to, stops } => LinearGradient::new(
            Point::from_xy(from.x, from.y),
            Point::from_xy(to.x, to.y),
            stops
                .iter()
                .map(|s| GradientStop::new(s.at, ts_color(s.color)))
                .collect(),
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap_or(tiny_skia::Shader::SolidColor(ts_color(
            stops.first().map_or(Color::rgb(0, 0, 0), |s| s.color),
        ))),
        UiPaint::Radial {
            center,
            radius,
            stops,
        } => RadialGradient::new(
            Point::from_xy(center.x, center.y),
            Point::from_xy(center.x, center.y),
            *radius,
            stops
                .iter()
                .map(|s| GradientStop::new(s.at, ts_color(s.color)))
                .collect(),
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap_or(tiny_skia::Shader::SolidColor(ts_color(
            stops.first().map_or(Color::rgb(0, 0, 0), |s| s.color),
        ))),
        UiPaint::Textured(texture) => texture_shader(*texture),
    };
    paint
}

/// Textura procedural como patrón repetido de píxeles (aproximación
/// declarada: moleteado/estrías/cepillado/papel sin shader por píxel).
fn texture_shader(texture: Texture) -> tiny_skia::Shader<'static> {
    let (base, pitch) = match texture {
        Texture::Knurl { base, pitch } | Texture::Ribbed { base, pitch } => (base, pitch),
        Texture::Brushed { base } | Texture::Paper { base } => (base, 3.0),
    };
    let cell = pitch.clamp(2.0, 16.0).round() as u32;
    let Some(mut tile) = Pixmap::new(cell, cell) else {
        return tiny_skia::Shader::SolidColor(ts_color(base));
    };
    let dark = base.darken(0.28);
    let light = base.lighten(0.18);
    for y in 0..cell {
        for x in 0..cell {
            let c = match texture {
                // Rombo de moleteado: diagonal clara, borde oscuro.
                Texture::Knurl { .. } if (x + y) % cell == 0 => light,
                Texture::Knurl { .. } if x == 0 || y == 0 => dark,
                // Estrías horizontales del cap de fader.
                Texture::Ribbed { .. } if y == 0 => dark,
                Texture::Ribbed { .. } if y == 1 => light,
                // Cepillado/papel: grano determinista por posición.
                Texture::Brushed { .. } | Texture::Paper { .. } if (x * 7 + y * 13) % 5 == 0 => {
                    dark
                }
                _ => base,
            };
            tile.pixels_mut()[(y * cell + x) as usize] = ts_color(c).premultiply().to_color_u8();
        }
    }
    // El shader toma prestado el tile: caché por hilo con fuga
    // acotada (un tile de ≤16×16 por textura distinta del tema,
    // nunca por repintado).
    thread_local! {
        static TILES: std::cell::RefCell<
            std::collections::HashMap<(u8, u32, u32), &'static Pixmap>,
        > = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let kind = match texture {
        Texture::Knurl { .. } => 0,
        Texture::Ribbed { .. } => 1,
        Texture::Brushed { .. } => 2,
        Texture::Paper { .. } => 3,
    };
    let key = (
        kind,
        u32::from_be_bytes([base.r, base.g, base.b, base.a]),
        cell,
    );
    let tile: &'static Pixmap = TILES.with(|tiles| {
        *tiles
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| Box::leak(Box::new(tile)))
    });
    tiny_skia::Pattern::new(
        tile.as_ref(),
        SpreadMode::Repeat,
        tiny_skia::FilterQuality::Nearest,
        1.0,
        Transform::identity(),
    )
}
