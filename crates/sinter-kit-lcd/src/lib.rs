//! Sinter Kit LCD: pantallas típicas de firmware custom.
//!
//! Framebuffer RGB565/RGB888/monocromo que rasteriza un subconjunto
//! declarado de la display list del kit, drivers ST7789/ILI9341 (SPI),
//! SSD1306 (I2C OLED), HD44780 (caracteres), fbdev y DRM/KMS para
//! Raspberry Pi, y UI de encoder para pantallas pequeñas. Los drivers
//! hablan con traits de bus: ningún HAL concreto en el núcleo.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod bus;
pub mod drivers;
pub mod font;
pub mod framebuffer;
pub mod hd44780;
mod prims;
pub mod raster;
pub mod ui;

#[cfg(feature = "linux")]
pub mod drm;
#[cfg(feature = "linux")]
pub mod linux;
#[cfg(feature = "pi")]
pub mod pi;

pub use drivers::{Display, SpiChip, SpiDisplay, Ssd1306};
pub use framebuffer::{Framebuffer, PixelFormat, Rotation};
pub use hd44780::Hd44780;
pub use ui::{LcdParam, LcdTheme, LcdUi};

#[cfg(test)]
mod tests;
