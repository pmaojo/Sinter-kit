//! Renderer wgpu nativo de la display list de `sinter-kit-ui`.
//!
//! Teselación propia, paint evaluado por píxel en WGSL (gradientes y
//! texturas procedurales), caché por capa y MSAA opcional. La carcasa
//! (winit, baseview, GPUI) da ventana y superficie; esto solo pinta.

#![forbid(unsafe_code)]

pub mod font;
pub mod geometry;
pub mod pipeline;
pub mod renderer;
pub mod shader;
pub mod shapes;
pub mod tessellate;
pub mod vertex;

pub use renderer::{FrameStats, Renderer};
pub use tessellate::{tessellate, tessellate_list, Mesh};
