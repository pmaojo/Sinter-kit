//! UI de firmware para LCD pequeña: páginas de parámetros con encoder
//! (giro + click para editar), lista con scroll, medidor y onda.
//! Funciona igual en color y en monocromo (tema de dos colores).

use crate::font;
use crate::framebuffer::Framebuffer;
use crate::raster::{draw_line, draw_text};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use sinter_kit_ui::color::Color;

#[derive(Debug, Clone)]
pub struct LcdParam {
    pub name: String,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub unit: String,
}

impl LcdParam {
    pub fn new(name: &str, value: f32, min: f32, max: f32, step: f32, unit: &str) -> Self {
        Self {
            name: name.into(),
            value,
            min,
            max,
            step,
            unit: unit.into(),
        }
    }
    fn normalized(&self) -> f32 {
        ((self.value - self.min) / (self.max - self.min).max(f32::EPSILON)).clamp(0.0, 1.0)
    }
    fn display(&self) -> String {
        if self.step >= 1.0 {
            format!("{:.0}{}", self.value, self.unit)
        } else if self.step >= 0.1 {
            format!("{:.1}{}", self.value, self.unit)
        } else {
            format!("{:.2}{}", self.value, self.unit)
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LcdTheme {
    pub bg: Color,
    pub fg: Color,
    pub accent: Color,
    pub dim: Color,
}

impl LcdTheme {
    #[must_use]
    pub fn color() -> Self {
        Self {
            bg: Color::rgb(12, 14, 18),
            fg: Color::rgb(235, 240, 245),
            accent: Color::rgb(255, 140, 40),
            dim: Color::rgb(90, 100, 115),
        }
    }
    #[must_use]
    pub fn mono() -> Self {
        Self {
            bg: Color::rgb(0, 0, 0),
            fg: Color::rgb(255, 255, 255),
            accent: Color::rgb(255, 255, 255),
            dim: Color::rgb(255, 255, 255),
        }
    }
}

pub struct LcdUi {
    pub title: String,
    pub params: Vec<LcdParam>,
    pub selected: usize,
    pub editing: bool,
    pub page: usize,
}

impl LcdUi {
    pub fn new(title: &str, params: Vec<LcdParam>) -> Self {
        Self {
            title: title.into(),
            params,
            selected: 0,
            editing: false,
            page: 0,
        }
    }

    /// Giro de encoder: mueve selección o edita el valor.
    pub fn encoder(&mut self, delta: i32) {
        if self.params.is_empty() || delta == 0 {
            return;
        }
        if self.editing {
            let p = &mut self.params[self.selected];
            p.value = (p.value + delta as f32 * p.step).clamp(p.min, p.max);
        } else {
            let n = self.params.len() as i32;
            self.selected = (self.selected as i32 + delta).rem_euclid(n) as usize;
        }
    }

    /// Click de encoder: entra/sale de edición.
    pub fn click(&mut self) {
        if !self.params.is_empty() {
            self.editing = !self.editing;
        }
    }

    /// Dibuja título + lista con scroll + barra del seleccionado.
    pub fn draw(&self, fb: &mut Framebuffer, theme: LcdTheme) {
        let (w, h) = (fb.width() as i32, fb.height() as i32);
        let scale = if h >= 200 {
            3
        } else if h >= 100 {
            2
        } else {
            1
        };
        let row_h = 5 * scale as i32 + 6;
        fb.clear(theme.bg);
        draw_text(
            &mut |x, y, c| fb.set_pixel(x, y, c),
            4,
            3,
            &self.title,
            scale,
            theme.accent,
        );
        draw_line(
            &mut |x, y, c| fb.set_pixel(x, y, c),
            0,
            row_h,
            w,
            row_h,
            1,
            theme.dim,
        );
        let visible = ((h - row_h - row_h) / row_h).max(1) as usize;
        let start = self
            .selected
            .saturating_sub(visible - 1)
            .min(self.params.len().saturating_sub(visible));
        for (i, p) in self.params.iter().enumerate().skip(start).take(visible) {
            let y = row_h + 3 + (i - start) as i32 * row_h;
            let sel = i == self.selected;
            if sel {
                fb.fill_rect(0, y - 2, w, row_h - 2, theme.accent);
            }
            let fg = if sel { theme.bg } else { theme.fg };
            draw_text(
                &mut |x, y, c| fb.set_pixel(x, y, c),
                6,
                y,
                &p.name,
                scale,
                fg,
            );
            let val = p.display();
            let vw = font::text_width(&val, scale) as i32;
            draw_text(
                &mut |x, y, c| fb.set_pixel(x, y, c),
                w - vw - 6,
                y,
                &val,
                scale,
                fg,
            );
        }
        // Barra de valor del seleccionado abajo.
        if let Some(p) = self.params.get(self.selected) {
            let y = h - row_h + 4;
            fb.fill_rect(4, y, w - 8, 4, theme.dim);
            let filled = ((w - 8) as f32 * p.normalized()) as i32;
            fb.fill_rect(4, y, filled, 4, theme.accent);
            if self.editing {
                draw_text(
                    &mut |x, y, c| fb.set_pixel(x, y, c),
                    w - 22,
                    3,
                    "EDIT",
                    1,
                    theme.accent,
                );
            }
        }
    }
}

/// Medidor horizontal con pico (0..=1).
pub fn draw_meter(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    level: f32,
    peak: f32,
    theme: LcdTheme,
) {
    fb.fill_rect(x, y, w, 6, theme.dim);
    fb.fill_rect(
        x,
        y,
        (w as f32 * level.clamp(0.0, 1.0)) as i32,
        6,
        theme.accent,
    );
    let px = x + (w as f32 * peak.clamp(0.0, 1.0)) as i32;
    fb.fill_rect(px.min(x + w - 2), y - 1, 2, 8, theme.fg);
}

/// Forma de onda monocroma o color: min/max por columna.
pub fn draw_waveform(
    fb: &mut Framebuffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    samples: &[f32],
    theme: LcdTheme,
) {
    draw_line(
        &mut |x, y, c| fb.set_pixel(x, y, c),
        x,
        y + h / 2,
        x + w,
        y + h / 2,
        1,
        theme.dim,
    );
    if samples.is_empty() || w <= 0 {
        return;
    }
    for col in 0..w {
        let start = col as usize * samples.len() / w as usize;
        let end = ((col as usize + 1) * samples.len() / w as usize).max(start + 1);
        let slice = &samples[start..end.min(samples.len())];
        let max = slice.iter().fold(f32::MIN, |a, &b| a.max(b));
        let min = slice.iter().fold(f32::MAX, |a, &b| a.min(b));
        let y0 = y + ((1.0 - max.clamp(-1.0, 1.0)) * h as f32 / 2.0) as i32;
        let y1 = y + ((1.0 - min.clamp(-1.0, 1.0)) * h as f32 / 2.0) as i32;
        draw_line(
            &mut |x, y, c| fb.set_pixel(x, y, c),
            x + col,
            y0,
            x + col,
            y1.max(y0),
            1,
            theme.fg,
        );
    }
}
