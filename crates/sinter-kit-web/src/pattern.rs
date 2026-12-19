//! Patrones procedurales Canvas2D y ayudantes de canvas (solo wasm32).

use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Rect, Texture};
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use web_sys::{CanvasPattern, CanvasRenderingContext2d, HtmlCanvasElement};

pub fn css(c: Color) -> String {
    format!(
        "rgba({},{},{},{:.3})",
        c.r,
        c.g,
        c.b,
        f32::from(c.a) / 255.0
    )
}

pub fn pattern(
    cache: &mut HashMap<String, CanvasPattern>,
    ctx: &CanvasRenderingContext2d,
    tex: Texture,
) -> Option<CanvasPattern> {
    let (key, base, pitch) = match tex {
        Texture::Knurl { base, pitch } => (format!("knurl{:?}{pitch}", base), base, pitch),
        Texture::Ribbed { base, pitch } => (format!("ribbed{:?}{pitch}", base), base, pitch),
        Texture::Brushed { base } => (format!("brushed{:?}", base), base, 4.0),
        Texture::Paper { base } => (format!("paper{:?}", base), base, 97.0),
    };
    if let Some(p) = cache.get(&key) {
        return Some(p.clone());
    }
    let size = pitch.ceil().max(4.0) as u32;
    let tile = make_canvas(size, size)?;
    let tile_ctx = tile
        .get_context("2d")
        .ok()??
        .dyn_into::<CanvasRenderingContext2d>()
        .ok()?;
    tile_ctx.set_fill_style_str(&css(base));
    tile_ctx.fill_rect(0.0, 0.0, f64::from(size), f64::from(size));
    match tex {
        Texture::Knurl { .. } => {
            tile_ctx.set_stroke_style_str(&css(base.lighten(0.16)));
            tile_ctx.set_line_width(0.8);
            line(&tile_ctx, 0.0, f64::from(size), f64::from(size), 0.0);
            tile_ctx.set_stroke_style_str(&css(base.darken(0.18)));
            line(&tile_ctx, 0.0, 0.0, f64::from(size), f64::from(size));
        }
        Texture::Ribbed { .. } => {
            tile_ctx.set_fill_style_str(&css(base.lighten(0.3)));
            tile_ctx.fill_rect(0.0, 0.0, f64::from(size), 1.1);
            tile_ctx.set_fill_style_str(&css(base.darken(0.32)));
            tile_ctx.fill_rect(0.0, f64::from(size) - 1.1, f64::from(size), 1.1);
        }
        Texture::Brushed { .. } | Texture::Paper { .. } => {
            // Grano determinista, como el patrón SVG de referencia.
            for i in 0..70 {
                let x = f64::from((i * 37 % 97) as u32 % size);
                let y = f64::from((i * 53 % 89) as u32 % size);
                tile_ctx.set_fill_style_str(if i % 3 == 0 {
                    "rgba(90,64,32,0.16)"
                } else {
                    "rgba(255,253,240,0.16)"
                });
                tile_ctx.begin_path();
                let _ = tile_ctx.arc(x, y, 0.8, 0.0, std::f64::consts::TAU);
                tile_ctx.fill();
            }
        }
    }
    let pattern = ctx
        .create_pattern_with_html_canvas_element(&tile, "repeat")
        .ok()??;
    cache.insert(key, pattern.clone());
    Some(pattern)
}

pub fn make_canvas(w: u32, h: u32) -> Option<HtmlCanvasElement> {
    let document = web_sys::window()?.document()?;
    let canvas = document
        .create_element("canvas")
        .ok()?
        .dyn_into::<HtmlCanvasElement>()
        .ok()?;
    canvas.set_width(w);
    canvas.set_height(h);
    Some(canvas)
}

fn line(ctx: &CanvasRenderingContext2d, x0: f64, y0: f64, x1: f64, y1: f64) {
    ctx.begin_path();
    ctx.move_to(x0, y0);
    ctx.line_to(x1, y1);
    ctx.stroke();
}

pub fn rounded_rect(ctx: &CanvasRenderingContext2d, rect: Rect, radius: f32) {
    let r = f64::from(radius.min(rect.w / 2.0).min(rect.h / 2.0).max(0.0));
    let (x, y, w, h) = (
        f64::from(rect.x),
        f64::from(rect.y),
        f64::from(rect.w),
        f64::from(rect.h),
    );
    ctx.move_to(x + r, y);
    ctx.line_to(x + w - r, y);
    let _ = ctx.arc(x + w - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0);
    ctx.line_to(x + w, y + h - r);
    let _ = ctx.arc(x + w - r, y + h - r, r, 0.0, std::f64::consts::FRAC_PI_2);
    ctx.line_to(x + r, y + h);
    let _ = ctx.arc(
        x + r,
        y + h - r,
        r,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
    );
    ctx.line_to(x, y + r);
    let _ = ctx.arc(
        x + r,
        y + r,
        r,
        std::f64::consts::PI,
        std::f64::consts::PI * 1.5,
    );
    ctx.close_path();
}
