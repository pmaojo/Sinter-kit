use crate::font;
use crate::framebuffer::Framebuffer;
use sinter_kit_ui::color::Color;

pub fn draw_text(fb: &mut Framebuffer, x: i32, y: i32, text: &str, scale: u32, color: Color) {
    let s = scale.max(1) as i32;
    for (i, ch) in text.chars().enumerate() {
        let gx = x + i as i32 * 4 * s;
        for (row, bits) in font::glyph(ch).iter().enumerate() {
            for (col, b) in bits.chars().enumerate() {
                if b == '#' {
                    fb.fill_rect(gx + col as i32 * s, y + row as i32 * s, s, s, color);
                }
            }
        }
    }
}

pub fn draw_line(fb: &mut Framebuffer, x0: i32, y0: i32, x1: i32, y1: i32, w: i32, color: Color) {
    let (mut x, mut y) = (x0, y0);
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        let r = (w.max(1) - 1) / 2;
        fb.fill_rect(x - r, y - r, w.max(1), w.max(1), color);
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
    fb: &mut Framebuffer,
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
                        fb.set_pixel(x, y, c);
                    }
                } else if let Some(c) = fill {
                    fb.set_pixel(x, y, c);
                }
            }
        }
    }
}
