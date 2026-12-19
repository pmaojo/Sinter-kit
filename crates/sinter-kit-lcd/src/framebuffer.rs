//! Framebuffer en RAM: RGB565, RGB888 o monocromo 1bpp, con rotación
//! lógica y región sucia para flush parcial por SPI/I2C.

use alloc::vec;
use alloc::vec::Vec;
use sinter_kit_ui::color::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Rgb565,
    Rgb888,
    Mono1,
}

impl PixelFormat {
    #[must_use]
    pub fn bytes_for(self, w: u32, h: u32) -> usize {
        match self {
            PixelFormat::Rgb565 => (w * h * 2) as usize,
            PixelFormat::Rgb888 => (w * h * 3) as usize,
            PixelFormat::Mono1 => ((w * h) as usize).div_ceil(8),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Rotation {
    #[default]
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

/// Rectángulo sucio en coordenadas físicas (las del panel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirtyRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

pub struct Framebuffer {
    pub format: PixelFormat,
    phys_w: u32,
    phys_h: u32,
    rotation: Rotation,
    data: Vec<u8>,
    dirty: Option<DirtyRect>,
}

impl Framebuffer {
    #[must_use]
    pub fn new(width: u32, height: u32, format: PixelFormat) -> Self {
        Self {
            format,
            phys_w: width,
            phys_h: height,
            rotation: Rotation::Deg0,
            data: vec![0; format.bytes_for(width, height)],
            dirty: None,
        }
    }

    /// Ancho lógico (tras rotación): lo que ve quien dibuja.
    #[must_use]
    pub fn width(&self) -> u32 {
        match self.rotation {
            Rotation::Deg90 | Rotation::Deg270 => self.phys_h,
            _ => self.phys_w,
        }
    }
    #[must_use]
    pub fn height(&self) -> u32 {
        match self.rotation {
            Rotation::Deg90 | Rotation::Deg270 => self.phys_w,
            _ => self.phys_h,
        }
    }
    #[must_use]
    pub fn phys_size(&self) -> (u32, u32) {
        (self.phys_w, self.phys_h)
    }
    #[must_use]
    pub fn rotation(&self) -> Rotation {
        self.rotation
    }
    pub fn set_rotation(&mut self, rotation: Rotation) {
        self.rotation = rotation;
        self.mark_all_dirty();
    }
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }
    pub fn mark_all_dirty(&mut self) {
        self.dirty = Some(DirtyRect {
            x: 0,
            y: 0,
            w: self.phys_w,
            h: self.phys_h,
        });
    }
    pub fn take_dirty(&mut self) -> Option<DirtyRect> {
        self.dirty.take()
    }
    #[must_use]
    pub fn dirty(&self) -> Option<DirtyRect> {
        self.dirty
    }

    fn to_phys(&self, x: i32, y: i32) -> Option<(u32, u32)> {
        if x < 0 || y < 0 || x >= self.width() as i32 || y >= self.height() as i32 {
            return None;
        }
        let (x, y) = (x as u32, y as u32);
        Some(match self.rotation {
            Rotation::Deg0 => (x, y),
            Rotation::Deg90 => (self.phys_w - 1 - y, x),
            Rotation::Deg180 => (self.phys_w - 1 - x, self.phys_h - 1 - y),
            Rotation::Deg270 => (y, self.phys_h - 1 - x),
        })
    }

    fn touch(&mut self, px: u32, py: u32) {
        self.dirty = Some(match self.dirty {
            None => DirtyRect {
                x: px,
                y: py,
                w: 1,
                h: 1,
            },
            Some(d) => {
                let x0 = d.x.min(px);
                let y0 = d.y.min(py);
                let x1 = (d.x + d.w).max(px + 1);
                let y1 = (d.y + d.h).max(py + 1);
                DirtyRect {
                    x: x0,
                    y: y0,
                    w: x1 - x0,
                    h: y1 - y0,
                }
            }
        });
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        let Some((px, py)) = self.to_phys(x, y) else {
            return;
        };
        self.set_phys(px, py, color);
        self.touch(px, py);
    }

    /// Como `set_pixel` sin tocar la región sucia: para rasterizar un
    /// frame entero marcando el dirty una vez con `mark_dirty_rect`.
    pub fn set_pixel_raw(&mut self, x: i32, y: i32, color: Color) {
        if let Some((px, py)) = self.to_phys(x, y) {
            self.set_phys(px, py, color);
        }
    }

    /// Marca sucio un rectángulo en coordenadas lógicas.
    pub fn mark_dirty_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        for (cx, cy) in [(x, y), (x + w - 1, y + h - 1)] {
            if let Some((px, py)) = self.to_phys(cx, cy) {
                self.touch(px, py);
            }
        }
    }

    /// Escribe en coordenadas físicas (drivers y conversores).
    pub fn set_phys(&mut self, px: u32, py: u32, color: Color) {
        if px >= self.phys_w || py >= self.phys_h {
            return;
        }
        match self.format {
            PixelFormat::Rgb565 => {
                let v = rgb565(color);
                let i = ((py * self.phys_w + px) * 2) as usize;
                self.data[i..i + 2].copy_from_slice(&v.to_le_bytes());
            }
            PixelFormat::Rgb888 => {
                let i = ((py * self.phys_w + px) * 3) as usize;
                self.data[i] = color.r;
                self.data[i + 1] = color.g;
                self.data[i + 2] = color.b;
            }
            PixelFormat::Mono1 => {
                let bit = (py * self.phys_w + px) as usize;
                let on = luminance(color) >= 128;
                if on {
                    self.data[bit / 8] |= 1 << (bit % 8);
                } else {
                    self.data[bit / 8] &= !(1 << (bit % 8));
                }
            }
        }
    }

    /// Lee en coordenadas lógicas (tras rotación): para mezclar alfa
    /// sobre lo ya pintado sea cual sea la rotación.
    #[must_use]
    pub fn get_pixel(&self, x: i32, y: i32) -> Color {
        match self.to_phys(x, y) {
            Some((px, py)) => self.get_phys(px, py),
            None => Color::rgb(0, 0, 0),
        }
    }

    #[must_use]
    pub fn get_phys(&self, px: u32, py: u32) -> Color {
        if px >= self.phys_w || py >= self.phys_h {
            return Color::rgb(0, 0, 0);
        }
        match self.format {
            PixelFormat::Rgb565 => {
                let i = ((py * self.phys_w + px) * 2) as usize;
                let v = u16::from_le_bytes([self.data[i], self.data[i + 1]]);
                Color::rgb(
                    ((v >> 11) as u8) << 3,
                    (((v >> 5) & 0x3f) as u8) << 2,
                    ((v & 0x1f) as u8) << 3,
                )
            }
            PixelFormat::Rgb888 => {
                let i = ((py * self.phys_w + px) * 3) as usize;
                Color::rgb(self.data[i], self.data[i + 1], self.data[i + 2])
            }
            PixelFormat::Mono1 => {
                let bit = (py * self.phys_w + px) as usize;
                if self.data[bit / 8] >> (bit % 8) & 1 == 1 {
                    Color::rgb(255, 255, 255)
                } else {
                    Color::rgb(0, 0, 0)
                }
            }
        }
    }

    pub fn clear(&mut self, color: Color) {
        for y in 0..self.phys_h {
            for x in 0..self.phys_w {
                self.set_phys(x, y, color);
            }
        }
        self.mark_all_dirty();
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set_pixel(xx, yy, color);
            }
        }
    }
}

#[must_use]
pub fn rgb565(c: Color) -> u16 {
    ((u16::from(c.r) & 0xf8) << 8) | ((u16::from(c.g) & 0xfc) << 3) | (u16::from(c.b) >> 3)
}

#[must_use]
pub fn luminance(c: Color) -> u8 {
    ((u32::from(c.r) * 54 + u32::from(c.g) * 182 + u32::from(c.b) * 19) >> 8) as u8
}
