use anyhow::anyhow;
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::prelude::*;
use esp_idf_hal::gpio::*;
use std::{thread, time::Duration}; // for .kHz()

use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
};

use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    let peripherals = Peripherals::take().unwrap();
    let i2c = peripherals.i2c0;
    let sda = peripherals.pins.gpio8;
    let scl = peripherals.pins.gpio9;

    // Configure Button pin to input with Pull Up
    let mut button = PinDriver::input(peripherals.pins.gpio6).unwrap();
    button.set_pull(Pull::Up).unwrap();

    let config = I2cConfig::new().baudrate(400u32.kHz().into());
    let i2c_driver =
        I2cDriver::new(i2c, sda, scl, &config).map_err(|e| anyhow!("I2C init error: {:?}", e))?;

    let interface = I2CDisplayInterface::new(i2c_driver);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display
        .init()
        .map_err(|e| anyhow!("Display init error: {:?}", e))?;
    display
        .flush()
        .map_err(|e| anyhow!("Flush error: {:?}", e))?;

    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    loop {
        display.clear(BinaryColor::Off)
            .map_err(|e| anyhow!("Display clear error: {:?}", e))?;

        let message = if button.is_low() {
            "H4x0ring reality..." 
        } else {
            "Fixing reality..." 
        };
        Text::new(message, Point::new(10, 32), style)
            .draw(&mut display)
            .map_err(|e| anyhow!("Draw error: {:?}", e))?;

        display
            .flush()
            .map_err(|e| anyhow!("Final flush error: {:?}", e))?;

        thread::sleep(Duration::from_millis(10));
    }
}
