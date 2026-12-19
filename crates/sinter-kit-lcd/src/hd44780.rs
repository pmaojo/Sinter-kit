//! HD44780 de caracteres 16x2 / 20x4 tras mochila I2C PCF8574
//! (la típica de los módulos azules). Sin framebuffer: celdas.

use crate::bus::I2cBus;
use alloc::string::String;
use alloc::vec::Vec;

pub struct Hd44780<I2C> {
    i2c: I2C,
    addr: u8,
    pub cols: u8,
    pub rows: u8,
    backlight: bool,
    lines: Vec<String>,
}

const ROW_OFFSETS: [u8; 4] = [0x00, 0x40, 0x14, 0x54];

impl<I2C: I2cBus> Hd44780<I2C> {
    pub fn new(i2c: I2C, cols: u8, rows: u8) -> Self {
        Self {
            i2c,
            addr: 0x27,
            cols,
            rows,
            backlight: true,
            lines: alloc::vec![String::new(); rows as usize],
        }
    }
    pub fn with_addr(mut self, addr: u8) -> Self {
        self.addr = addr;
        self
    }

    fn write4(&mut self, nibble: u8, rs: bool) -> Result<(), I2C::Error> {
        // PCF8574: P7..P4 = D7..D4, P3 = backlight, P2 = E, P1 = RW, P0 = RS
        let base = (nibble << 4) | if self.backlight { 0x08 } else { 0 } | u8::from(rs);
        self.i2c.write(self.addr, &[base | 0x04])?; // E alto
        self.i2c.write(self.addr, &[base]) // E bajo: latch
    }
    fn send(&mut self, byte: u8, rs: bool) -> Result<(), I2C::Error> {
        self.write4(byte >> 4, rs)?;
        self.write4(byte & 0x0f, rs)
    }
    fn cmd(&mut self, byte: u8) -> Result<(), I2C::Error> {
        self.send(byte, false)
    }

    pub fn init(&mut self) -> Result<(), I2C::Error> {
        // Secuencia 4 bits de datasheet (retardos a cargo del caller).
        self.write4(0x03, false)?;
        self.write4(0x03, false)?;
        self.write4(0x03, false)?;
        self.write4(0x02, false)?;
        self.cmd(0x28)?; // 4 bits, 2 líneas, 5x8
        self.cmd(0x0c)?; // display on, sin cursor
        self.cmd(0x06)?; // entrada incremental
        self.clear()
    }

    pub fn clear(&mut self) -> Result<(), I2C::Error> {
        for line in &mut self.lines {
            line.clear();
        }
        self.cmd(0x01)
    }

    pub fn set_backlight(&mut self, on: bool) -> Result<(), I2C::Error> {
        self.backlight = on;
        self.i2c.write(self.addr, &[if on { 0x08 } else { 0 }])
    }

    /// Escribe una línea completa (rellena con espacios hasta cols).
    pub fn write_line(&mut self, row: u8, text: &str) -> Result<(), I2C::Error> {
        if row >= self.rows {
            return Ok(());
        }
        self.lines[row as usize] = text.into();
        self.cmd(0x80 | ROW_OFFSETS[row as usize])?;
        let mut chars = text.chars();
        for _ in 0..self.cols {
            let c = chars.next().unwrap_or(' ');
            self.send(if c.is_ascii() { c as u8 } else { b'?' }, true)?;
        }
        Ok(())
    }

    /// Estado actual para el simulador.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }
}
