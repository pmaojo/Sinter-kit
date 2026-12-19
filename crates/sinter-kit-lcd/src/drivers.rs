//! Drivers ST7789 / ILI9341 (SPI, RGB565) y SSD1306 (I2C, monocromo).
//! Secuencias de init de datasheet; flush solo de la región sucia.

use crate::bus::{Backlight, I2cBus, OutputPin, SpiBus};
use crate::framebuffer::{rgb565, Framebuffer, Rotation};
use alloc::vec::Vec;
use core::fmt::Debug;

/// Una pantalla física: tamaño, flush de región sucia, rotación, brillo.
pub trait Display {
    type Error: Debug;
    fn size(&self) -> (u32, u32);
    fn flush(&mut self, fb: &mut Framebuffer) -> Result<(), Self::Error>;
    fn set_rotation(&mut self, rotation: Rotation) -> Result<(), Self::Error>;
    fn set_brightness(&mut self, _level: u8) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiChip {
    St7789,
    Ili9341,
}

/// LCD SPI típica: ST7789 240x240 / 320x240, ILI9341 320x240.
pub struct SpiDisplay<SPI, DC, RST, BL> {
    spi: SPI,
    dc: DC,
    rst: RST,
    backlight: BL,
    chip: SpiChip,
    width: u32,
    height: u32,
    rotation: Rotation,
    /// Desplazamiento de ventana (ST7789 240x240 suele llevar offset).
    pub col_offset: u16,
    pub row_offset: u16,
}

impl<SPI, DC, RST, BL> SpiDisplay<SPI, DC, RST, BL>
where
    SPI: SpiBus,
    DC: OutputPin<Error = SPI::Error>,
    RST: OutputPin<Error = SPI::Error>,
    BL: Backlight<Error = SPI::Error>,
{
    pub fn new(
        spi: SPI,
        dc: DC,
        rst: RST,
        backlight: BL,
        chip: SpiChip,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            spi,
            dc,
            rst,
            backlight,
            chip,
            width,
            height,
            rotation: Rotation::Deg0,
            col_offset: 0,
            row_offset: 0,
        }
    }

    /// Acceso al bus (tests y diagnóstico).
    pub fn bus(&self) -> &SPI {
        &self.spi
    }

    fn cmd(&mut self, c: u8) -> Result<(), SPI::Error> {
        self.dc.set_low()?;
        self.spi.write(&[c])
    }
    fn data(&mut self, bytes: &[u8]) -> Result<(), SPI::Error> {
        self.dc.set_high()?;
        self.spi.write(bytes)
    }
    fn cmd_data(&mut self, c: u8, bytes: &[u8]) -> Result<(), SPI::Error> {
        self.cmd(c)?;
        if !bytes.is_empty() {
            self.data(bytes)?;
        }
        Ok(())
    }

    /// Reset hardware + init. El caller espera los retardos de datasheet
    /// entre reset y uso si su HAL lo exige (aquí no hay reloj).
    pub fn init(&mut self) -> Result<(), SPI::Error> {
        let _ = self.rst.set_low();
        let _ = self.rst.set_high();
        match self.chip {
            SpiChip::St7789 => {
                self.cmd(0x01)?; // SWRESET
                self.cmd(0x11)?; // SLPOUT
                self.cmd_data(0x3a, &[0x55])?; // COLMOD RGB565
                self.cmd_data(0x36, &[0x00])?; // MADCTL
                self.cmd(0x21)?; // INVON (paneles IPS típicos)
                self.cmd(0x13)?; // NORON
                self.cmd(0x29)?; // DISPON
            }
            SpiChip::Ili9341 => {
                self.cmd(0x01)?;
                self.cmd_data(0xcf, &[0x00, 0xc1, 0x30])?;
                self.cmd_data(0xed, &[0x64, 0x03, 0x12, 0x81])?;
                self.cmd_data(0xe8, &[0x85, 0x00, 0x78])?;
                self.cmd_data(0xcb, &[0x39, 0x2c, 0x00, 0x34, 0x02])?;
                self.cmd_data(0xf7, &[0x20])?;
                self.cmd_data(0xea, &[0x00, 0x00])?;
                self.cmd_data(0xc0, &[0x23])?; // power
                self.cmd_data(0xc1, &[0x10])?;
                self.cmd_data(0xc5, &[0x3e, 0x28])?; // VCOM
                self.cmd_data(0xc7, &[0x86])?;
                self.cmd_data(0x36, &[0x48])?; // MADCTL BGR
                self.cmd_data(0x3a, &[0x55])?;
                self.cmd_data(0xb1, &[0x00, 0x18])?;
                self.cmd_data(0xb6, &[0x08, 0x82, 0x27])?;
                self.cmd_data(0xf2, &[0x00])?;
                self.cmd_data(0x26, &[0x01])?; // gamma
                self.cmd(0x11)?;
                self.cmd(0x29)?;
            }
        }
        Ok(())
    }

    fn madctl(&self) -> u8 {
        let base = match self.chip {
            SpiChip::St7789 => 0x00,
            SpiChip::Ili9341 => 0x08, // BGR
        };
        base | match self.rotation {
            Rotation::Deg0 => 0x00,
            Rotation::Deg90 => 0x60,  // MV|MX
            Rotation::Deg180 => 0xc0, // MX|MY
            Rotation::Deg270 => 0xa0, // MV|MY
        }
    }
}

impl<SPI, DC, RST, BL> Display for SpiDisplay<SPI, DC, RST, BL>
where
    SPI: SpiBus,
    DC: OutputPin<Error = SPI::Error>,
    RST: OutputPin<Error = SPI::Error>,
    BL: Backlight<Error = SPI::Error>,
{
    type Error = SPI::Error;
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    fn set_rotation(&mut self, rotation: Rotation) -> Result<(), Self::Error> {
        self.rotation = rotation;
        let m = self.madctl();
        self.cmd_data(0x36, &[m])
    }
    fn set_brightness(&mut self, level: u8) -> Result<(), Self::Error> {
        self.backlight.set_brightness(level)
    }
    fn flush(&mut self, fb: &mut Framebuffer) -> Result<(), Self::Error> {
        let Some(d) = fb.take_dirty() else {
            return Ok(());
        };
        let x0 = d.x as u16 + self.col_offset;
        let x1 = (d.x + d.w - 1) as u16 + self.col_offset;
        let y0 = d.y as u16 + self.row_offset;
        let y1 = (d.y + d.h - 1) as u16 + self.row_offset;
        self.cmd_data(0x2a, &[hi(x0), lo(x0), hi(x1), lo(x1)])?;
        self.cmd_data(0x2b, &[hi(y0), lo(y0), hi(y1), lo(y1)])?;
        self.cmd(0x2c)?;
        let mut buf: Vec<u8> = Vec::with_capacity((d.w * d.h * 2) as usize);
        for y in d.y..d.y + d.h {
            for x in d.x..d.x + d.w {
                buf.extend_from_slice(&rgb565(fb.get_phys(x, y)).to_be_bytes());
            }
        }
        self.data(&buf)
    }
}

fn hi(v: u16) -> u8 {
    (v >> 8) as u8
}
fn lo(v: u16) -> u8 {
    v as u8
}

/// OLED SSD1306 128x64 (o 128x32) por I2C, monocromo por páginas.
pub struct Ssd1306<I2C> {
    i2c: I2C,
    addr: u8,
    width: u32,
    height: u32,
}

impl<I2C: I2cBus> Ssd1306<I2C> {
    pub fn new(i2c: I2C, width: u32, height: u32) -> Self {
        Self {
            i2c,
            addr: 0x3c,
            width,
            height,
        }
    }
    pub fn with_addr(mut self, addr: u8) -> Self {
        self.addr = addr;
        self
    }
    fn cmds(&mut self, bytes: &[u8]) -> Result<(), I2C::Error> {
        let mut buf = alloc::vec![0x00];
        buf.extend_from_slice(bytes);
        self.i2c.write(self.addr, &buf)
    }
    pub fn init(&mut self) -> Result<(), I2C::Error> {
        let mux = (self.height - 1) as u8;
        self.cmds(&[
            0xae, 0xd5, 0x80, 0xa8, mux, 0xd3, 0x00, 0x40, 0x8d, 0x14, 0x20, 0x00, 0xa1, 0xc8,
            0xda, 0x12, 0x81, 0xcf, 0xd9, 0xf1, 0xdb, 0x40, 0xa4, 0xa6, 0xaf,
        ])
    }
}

impl<I2C: I2cBus> Display for Ssd1306<I2C> {
    type Error = I2C::Error;
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    fn set_rotation(&mut self, rotation: Rotation) -> Result<(), Self::Error> {
        // 180° por remap de segmentos + COM; 90/270 no caben en el chip.
        match rotation {
            Rotation::Deg180 => self.cmds(&[0xa0, 0xc0]),
            _ => self.cmds(&[0xa1, 0xc8]),
        }
    }
    fn set_brightness(&mut self, level: u8) -> Result<(), Self::Error> {
        self.cmds(&[0x81, level])
    }
    fn flush(&mut self, fb: &mut Framebuffer) -> Result<(), Self::Error> {
        let Some(d) = fb.take_dirty() else {
            return Ok(());
        };
        let page0 = d.y / 8;
        let page1 = (d.y + d.h - 1) / 8;
        self.cmds(&[
            0x21,
            d.x as u8,
            (d.x + d.w - 1) as u8,
            0x22,
            page0 as u8,
            page1 as u8,
        ])?;
        let mut buf = alloc::vec![0x40];
        for page in page0..=page1 {
            for x in d.x..d.x + d.w {
                let mut byte = 0u8;
                for bit in 0..8 {
                    let y = page * 8 + bit;
                    if y < self.height && fb.get_phys(x, y).r > 0 {
                        byte |= 1 << bit;
                    }
                }
                buf.push(byte);
            }
        }
        self.i2c.write(self.addr, &buf)
    }
}
