//! Adaptadores rppal para Raspberry Pi (feature `pi`): SPI0, GPIO e I2C1
//! tras los traits de bus. Sin verificar en hardware desde aquí.

use crate::bus::{I2cBus, OutputPin, SpiBus};
use rppal::gpio::OutputPin as GpioOut;
use rppal::i2c::I2c;
use rppal::spi::Spi;

#[derive(Debug)]
pub enum PiError {
    Spi(rppal::spi::Error),
    Gpio(rppal::gpio::Error),
    I2c(rppal::i2c::Error),
}

pub struct PiSpi(pub Spi);
impl SpiBus for PiSpi {
    type Error = PiError;
    fn write(&mut self, bytes: &[u8]) -> Result<(), PiError> {
        self.0.write(bytes).map(|_| ()).map_err(PiError::Spi)
    }
}

pub struct PiPin(pub GpioOut);
impl OutputPin for PiPin {
    type Error = PiError;
    fn set_high(&mut self) -> Result<(), PiError> {
        self.0.set_high();
        Ok(())
    }
    fn set_low(&mut self) -> Result<(), PiError> {
        self.0.set_low();
        Ok(())
    }
}

pub struct PiI2c(pub I2c);
impl I2cBus for PiI2c {
    type Error = PiError;
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), PiError> {
        self.0
            .set_slave_address(u16::from(addr))
            .map_err(PiError::I2c)?;
        self.0.write(bytes).map(|_| ()).map_err(PiError::I2c)
    }
}
