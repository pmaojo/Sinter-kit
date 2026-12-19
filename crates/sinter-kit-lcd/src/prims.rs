//! Primitivas geométricas sin destino: emiten píxeles a un sink y quien
//! llama decide (framebuffer directo en la UI de encoder, o el
//! rasterizador con recorte y mezcla alfa). Así el clip y el alfa viven
//! en un solo sitio.

use crate::font;
use sinter_kit_ui::color::Color;

pub fn draw_text(
    sink: &mut impl FnMut(i32, i32, Color),
    x: i32,
    y: i32,
    text: &str,
    scale: u32,
    color: Color,
) {
    let s = scale.max(1) as i32;
    for (i, ch) in text.chars().enumerate() {
        let gx = x + i as i32 * 4 * s;
        for (row, bits) in font::glyph(ch).iter().enumerate() {
            for (col, b) in bits.chars().enumerate() {
                if b == '#' {
                    for dy in 0..s {
                        for dx in 0..s {
                            sink(gx + col as i32 * s + dx, y + row as i32 * s + dy, color);
                        }
                    }
                }
            }
        }
    }
}

pub fn draw_line(
    sink: &mut impl FnMut(i32, i32, Color),
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    w: i32,
    color: Color,
) {
    let (mut x, mut y) = (x0, y0);
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let w = w.max(1);
    let r = (w - 1) / 2;
    loop {
        for yy in y - r..y - r + w {
            for xx in x - r..x - r + w {
                sink(xx, yy, color);
            }
        }
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

pub fn draw_circle(
    sink: &mut impl FnMut(i32, i32, Color),
    cx: i32,
    cy: i32,
    r: i32,
    fill: Option<Color>,
    stroke: Option<Color>,
) {
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            let d2 = (x - cx) * (x - cx) + (y - cy) * (y - cy);
            if d2 <= r * r {
                if d2 > (r - 1) * (r - 1) {
                    if let Some(c) = stroke.or(fill) {
                        sink(x, y, c);
                    }
                } else if let Some(c) = fill {
                    sink(x, y, c);
                }
            }
        }
    }
}
