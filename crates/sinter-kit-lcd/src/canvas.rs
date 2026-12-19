//! Contexto de raster: transformación panel→pantalla, pila de
//! recortes redondeados y el único punto de escritura de píxeles
//! (`put_cov`: cobertura de recorte + mezcla alfa).

use crate::framebuffer::Framebuffer;
use crate::paint::Prepared;
use alloc::vec::Vec;
use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::Point;

/// Recorte redondeado en px de pantalla.
#[derive(Clone, Copy)]
pub(crate) struct Clip {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
    pub(crate) r: f32,
}

impl Clip {
    /// Distancia con signo al borde (negativa dentro) en `(px, py)`.
    pub(crate) fn sdf(&self, px: f32, py: f32) -> f32 {
        let r = self.r.min(self.w / 2.0).min(self.h / 2.0).max(0.0);
        let qx = (px - (self.x + self.w / 2.0)).abs() - (self.w / 2.0 - r);
        let qy = (py - (self.y + self.h / 2.0)).abs() - (self.h / 2.0 - r);
        let (ax, ay) = (qx.max(0.0), qy.max(0.0));
        (ax * ax + ay * ay).sqrt() + qx.max(qy).min(0.0) - r
    }
}

pub(crate) struct Ctx {
    pub(crate) s: f32,
    pub(crate) inv_s: f32,
    pub(crate) ox: f32,
    pub(crate) oy: f32,
    pub(crate) clips: Vec<Clip>,
    /// Buffers reutilizados entre paths: cero asignaciones por frame
    /// tras el primero.
    pub(crate) scratch_pts: Vec<Point>,
    pub(crate) scratch_ranges: Vec<(usize, usize, bool)>,
    pub(crate) scratch_nodes: Vec<f32>,
}

impl Ctx {
    pub(crate) fn dev(&self, p: Point) -> (f32, f32) {
        (p.x * self.s + self.ox, p.y * self.s + self.oy)
    }
    /// Centro del píxel de pantalla en coordenadas de panel.
    pub(crate) fn panel(&self, x: i32, y: i32) -> (f32, f32) {
        (
            (x as f32 + 0.5 - self.ox) * self.inv_s,
            (y as f32 + 0.5 - self.oy) * self.inv_s,
        )
    }
    pub(crate) fn put(&self, fb: &mut Framebuffer, x: i32, y: i32, c: Color) {
        self.put_cov(fb, x, y, c, 1.0);
    }
    pub(crate) fn put_cov(&self, fb: &mut Framebuffer, x: i32, y: i32, c: Color, cov: f32) {
        let mut a = f32::from(c.a) / 255.0 * cov;
        if a <= 0.0 {
            return;
        }
        for clip in &self.clips {
            a *= (0.5 - clip.sdf(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
            if a <= 0.0 {
                return;
            }
        }
        if a >= 0.999 {
            fb.set_pixel_raw(x, y, c);
        } else {
            // Mezcla sobre el framebuffer ya cuantizado (RGB565/mono):
            // error de redondeo asumido, sin buffer alfa aparte.
            let bg = fb.get_pixel(x, y);
            fb.set_pixel_raw(x, y, bg.mix(c, a));
        }
    }
    /// Rango de píxeles a iterar: bbox pedido ∩ pantalla ∩ recortes.
    pub(crate) fn range(
        &self,
        fb: &Framebuffer,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
    ) -> (i32, i32, i32, i32) {
        let (mut x0, mut y0, mut x1, mut y1) = (x0, y0, x1, y1);
        for c in &self.clips {
            x0 = x0.max(c.x);
            y0 = y0.max(c.y);
            x1 = x1.min(c.x + c.w);
            y1 = y1.min(c.y + c.h);
        }
        (
            (x0.floor() as i32).max(0),
            (y0.floor() as i32).max(0),
            (x1.ceil() as i32).min(fb.width() as i32),
            (y1.ceil() as i32).min(fb.height() as i32),
        )
    }
    pub(crate) fn paint(&self, fb: &mut Framebuffer, x: i32, y: i32, p: &Prepared, cov: f32) {
        if let Prepared::Solid(c) = p {
            self.put_cov(fb, x, y, *c, cov);
            return;
        }
        let (px, py) = self.panel(x, y);
        let c = p.at(px, py, self.s);
        self.put_cov(fb, x, y, c, cov);
    }
}
