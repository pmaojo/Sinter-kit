//! Renderer wgpu nativo de la display list de `sinter-kit-ui`.
//!
//! Teselación propia, paint evaluado por píxel en WGSL (gradientes y
//! texturas procedurales), caché por capa y MSAA opcional. La carcasa
//! (winit, baseview, GPUI) da ventana y superficie; esto solo pinta.

#![forbid(unsafe_code)]

/// Fuente de trazos compartida: vive en `sinter-kit-ui` (dueño de la
/// display list) para que el raster software del editor la use sin
/// arrastrar wgpu; se reexporta para no romper la API.
pub use sinter_kit_ui::font;
pub mod geometry;
pub mod pipeline;
pub mod renderer;
pub mod shader;
pub mod shapes;
pub mod tessellate;
pub mod vertex;

pub use renderer::{FrameStats, Renderer};
pub use tessellate::{tessellate, tessellate_list, Mesh};
