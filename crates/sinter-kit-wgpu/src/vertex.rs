//! Vértice y paint codificado para el shader: gradientes y texturas
//! procedurales se evalúan por píxel en WGSL, no por vértice.

use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Paint, Point, Texture};

pub const MODE_SOLID: f32 = 0.0;
pub const MODE_LINEAR: f32 = 1.0;
pub const MODE_RADIAL: f32 = 2.0;
pub const MODE_KNURL: f32 = 3.0;
pub const MODE_RIBBED: f32 = 4.0;
pub const MODE_BRUSHED: f32 = 5.0;
pub const MODE_PAPER: f32 = 6.0;
pub const MODE_SHADOW: f32 = 7.0;

/// Vértice en coordenadas de panel; el uniform escala a NDC.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub c0: [f32; 4],
    pub c1: [f32; 4],
    pub c2: [f32; 4],
    /// modo, parada1, parada2, pitch de textura
    pub params: [f32; 4],
    /// desde/centro xy, hasta/radio xy
    pub geom: [f32; 4],
}

fn linear(c: Color) -> [f32; 4] {
    let f = |v: u8| {
        let s = f32::from(v) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    [f(c.r), f(c.g), f(c.b), f32::from(c.a) / 255.0]
}

/// Paint listo para estampar en cada vértice de una forma.
#[derive(Debug, Clone, Copy)]
pub struct PaintData {
    c0: [f32; 4],
    c1: [f32; 4],
    c2: [f32; 4],
    params: [f32; 4],
    geom: [f32; 4],
}

impl PaintData {
    #[must_use]
    pub fn solid(c: Color) -> Self {
        Self {
            c0: linear(c),
            c1: linear(c),
            c2: linear(c),
            params: [MODE_SOLID, 0.0, 1.0, 0.0],
            geom: [0.0; 4],
        }
    }
    #[must_use]
    pub fn shadow(alpha: f32) -> Self {
        Self {
            c0: [0.0, 0.0, 0.0, alpha],
            c1: [0.0; 4],
            c2: [0.0; 4],
            params: [MODE_SHADOW, 0.0, 1.0, 0.0],
            geom: [0.0; 4],
        }
    }
    #[must_use]
    pub fn from_paint(paint: &Paint, shape_center: Point) -> Self {
        match paint {
            Paint::Solid(c) => Self::solid(*c),
            Paint::Linear { from, to, stops } => {
                Self::gradient(MODE_LINEAR, stops, [from.x, from.y, to.x, to.y])
            }
            Paint::Radial {
                center,
                radius,
                stops,
            } => Self::gradient(MODE_RADIAL, stops, [center.x, center.y, *radius, 0.0]),
            Paint::Textured(tex) => {
                let (mode, base, pitch) = match tex {
                    Texture::Knurl { base, pitch } => (MODE_KNURL, *base, *pitch),
                    Texture::Ribbed { base, pitch } => (MODE_RIBBED, *base, *pitch),
                    Texture::Brushed { base } => (MODE_BRUSHED, *base, 3.0),
                    Texture::Paper { base } => (MODE_PAPER, *base, 3.0),
                };
                Self {
                    c0: linear(base),
                    c1: linear(base.lighten(0.16)),
                    c2: linear(base.darken(0.18)),
                    params: [mode, 0.0, 1.0, pitch.max(1.0)],
                    geom: [shape_center.x, shape_center.y, 0.0, 0.0],
                }
            }
        }
    }
    fn gradient(mode: f32, stops: &[sinter_kit_ui::display::Stop], geom: [f32; 4]) -> Self {
        // El shader lleva 3 paradas; con más, se muestrean primera/mitad/última.
        let pick = |i: usize| stops.get(i).copied();
        let first = pick(0);
        let last = stops.last().copied();
        let mid = if stops.len() > 2 {
            pick(stops.len() / 2)
        } else {
            last
        };
        let col = |s: Option<sinter_kit_ui::display::Stop>| {
            s.map_or([0.0, 0.0, 0.0, 1.0], |s| linear(s.color))
        };
        Self {
            c0: col(first),
            c1: col(mid),
            c2: col(last),
            params: [
                mode,
                mid.map_or(1.0, |s| s.at),
                last.map_or(1.0, |s| s.at),
                0.0,
            ],
            geom,
        }
    }
    #[must_use]
    pub fn vertex(&self, p: Point) -> Vertex {
        Vertex {
            pos: [p.x, p.y],
            c0: self.c0,
            c1: self.c1,
            c2: self.c2,
            params: self.params,
            geom: self.geom,
        }
    }
    /// Vértice con alfa multiplicado (borde de sombra difuminada).
    #[must_use]
    pub fn vertex_alpha(&self, p: Point, alpha_scale: f32) -> Vertex {
        let mut v = self.vertex(p);
        v.c0[3] *= alpha_scale;
        v
    }
}

impl Vertex {
    /// Bytes little-endian para `queue.write_buffer`, sin bytemuck.
    #[must_use]
    pub fn bytes(vertices: &[Vertex]) -> Vec<u8> {
        let mut out = Vec::with_capacity(vertices.len() * 88);
        for v in vertices {
            for f in v
                .pos
                .iter()
                .chain(&v.c0)
                .chain(&v.c1)
                .chain(&v.c2)
                .chain(&v.params)
                .chain(&v.geom)
            {
                out.extend_from_slice(&f.to_ne_bytes());
            }
        }
        out
    }
    #[must_use]
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
            0 => Float32x2, 1 => Float32x4, 2 => Float32x4,
            3 => Float32x4, 4 => Float32x4, 5 => Float32x4
        ];
        wgpu::VertexBufferLayout {
            array_stride: 88,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRS,
        }
    }
}
