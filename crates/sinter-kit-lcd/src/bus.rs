//! Buses abstractos: ningún driver conoce un HAL concreto. En Pi se
//! enchufa rppal (feature `pi`); en un micro, el HAL que sea; en tests,
//! el mock que graba bytes.

use alloc::vec::Vec;
use core::fmt::Debug;

pub trait SpiBus {
    type Error: Debug;
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;
}

pub trait I2cBus {
    type Error: Debug;
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), Self::Error>;
}

/// Pin de salida digital (DC, RST, backlight on/off).
pub trait OutputPin {
    type Error: Debug;
    fn set_high(&mut self) -> Result<(), Self::Error>;
    fn set_low(&mut self) -> Result<(), Self::Error>;
}

/// Backlight con brillo 0..=255 (PWM donde exista).
pub trait Backlight {
    type Error: Debug;
    fn set_brightness(&mut self, level: u8) -> Result<(), Self::Error>;
}

impl<P: OutputPin> Backlight for P {
    type Error = P::Error;
    fn set_brightness(&mut self, level: u8) -> Result<(), Self::Error> {
        if level == 0 {
            self.set_low()
        } else {
            self.set_high()
        }
    }
}

/// Bus grabador para tests y simulador: guarda (dc, bytes) o (addr, bytes).
#[derive(Debug, Default)]
pub struct MockBus {
    pub spi: Vec<(bool, Vec<u8>)>,
    pub i2c: Vec<(u8, Vec<u8>)>,
    pub dc: bool,
}

impl SpiBus for MockBus {
    type Error = core::convert::Infallible;
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.spi.push((self.dc, bytes.to_vec()));
        Ok(())
    }
}

impl I2cBus for MockBus {
    type Error = core::convert::Infallible;
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), Self::Error> {
        self.i2c.push((addr, bytes.to_vec()));
        Ok(())
    }
}

/// Pin grabador.
#[derive(Debug, Default)]
pub struct MockPin {
    pub high: bool,
    pub transitions: u32,
}

impl OutputPin for MockPin {
    type Error = core::convert::Infallible;
    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.high = true;
        self.transitions += 1;
        Ok(())
    }
    fn set_low(&mut self) -> Result<(), Self::Error> {
        self.high = false;
        self.transitions += 1;
        Ok(())
    }
}
