//! ST7789 240x240 en Raspberry Pi por SPI0 (feature `pi`).
//! Cableado: MOSI GPIO10, SCLK GPIO11, CE0 GPIO8, DC GPIO25,
//! RST GPIO27, BL GPIO24. Sin verificar en hardware desde aquí.

use rppal::gpio::Gpio;
use rppal::spi::{Bus, Mode, SlaveSelect, Spi};
use sinter_kit_lcd::drivers::{Display, SpiChip, SpiDisplay};
use sinter_kit_lcd::framebuffer::{Framebuffer, PixelFormat};
use sinter_kit_lcd::pi::{PiPin, PiSpi};
use sinter_kit_lcd::ui::{LcdParam, LcdTheme, LcdUi};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spi = Spi::new(Bus::Spi0, SlaveSelect::Ss0, 40_000_000, Mode::Mode0)?;
    let gpio = Gpio::new()?;
    let dc = PiPin(gpio.get(25)?.into_output());
    let rst = PiPin(gpio.get(27)?.into_output());
    let bl = PiPin(gpio.get(24)?.into_output());
    let mut disp = SpiDisplay::new(PiSpi(spi), dc, rst, bl, SpiChip::St7789, 240, 240);
    disp.init().map_err(|e| format!("{e:?}"))?;
    disp.set_brightness(255).map_err(|e| format!("{e:?}"))?;
    let ui = LcdUi::new(
        "SINTER KIT",
        vec![LcdParam::new("TEMPO", 132.0, 60.0, 200.0, 1.0, "BPM")],
    );
    let mut fb = Framebuffer::new(240, 240, PixelFormat::Rgb565);
    ui.draw(&mut fb, LcdTheme::color());
    disp.flush(&mut fb).map_err(|e| format!("{e:?}"))?;
    Ok(())
}
