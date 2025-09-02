use anyhow::{Result,anyhow};
use esp_idf_hal::i2c::{I2C0, I2cConfig, I2cDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::prelude::*;
use esp_idf_hal::gpio::*;

use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
use ssd1306::mode::BufferedGraphicsMode;

use embedded_graphics::{
    prelude::*,
    pixelcolor::BinaryColor,
    mono_font::{ascii::FONT_6X10, MonoTextStyle, MonoFont},
    text::Text
};

pub struct BoardFascade<'a> {
    pub display: Ssd1306<I2CInterface<I2cDriver<'a>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>,
    up_button: PinDriver<'a, AnyIOPin, Input>,
    down_button: PinDriver<'a, AnyIOPin, Input>,
    ok_button: PinDriver<'a, AnyIOPin, Input>,
    text_style: MonoTextStyle<'a, BinaryColor>,
}

impl BoardFascade<'_> {
    pub fn from_config<'a>(board_config: BoardConfig, display_config: BoardDisplayConfig<'a>) -> Result<BoardFascade<'a>> {
        esp_idf_svc::sys::link_patches();

        // Configure Button pin to input with Pull Up
        let mut up_button = PinDriver::input(board_config.up_button_pin)?;
        let mut down_button = PinDriver::input(board_config.down_button_pin)?;
        let mut ok_button = PinDriver::input(board_config.ok_button_pin)?;

        ok_button.set_pull(Pull::Up)?;
        up_button.set_pull(Pull::Up)?;
        down_button.set_pull(Pull::Up)?;

        let i2c_driver =
            I2cDriver::new(board_config.i2c, board_config.sda_pin, board_config.scl_pin, &board_config.i2c_config)
            .map_err(|e| anyhow!("I2C init error: {:?}", e))?;

        let interface = I2CDisplayInterface::new(i2c_driver);
        let display = Ssd1306::new(interface, display_config.display_size, display_config.display_rotation)
            .into_buffered_graphics_mode();

        let fascade = BoardFascade {
            display: display,
            up_button: up_button,
            down_button: down_button,
            ok_button: ok_button,
            text_style: display_config.style

        };
        Ok(fascade)
    }

    pub fn init(&mut self) -> Result<&mut Self> {
        self.display
            .init()
            .map_err(|e| anyhow!("Display init error: {:?}", e))?;

        self.flush_display()?;
        self.clear_display()?;
        Ok(self)
    }

    pub fn is_down_button_pressed(&self) -> bool {
        self.down_button.is_low()
    }

    pub fn is_up_button_pressed(&self) -> bool {
        self.up_button.is_low()
    }

    pub fn is_ok_button_pressed(&self) -> bool {
        self.ok_button.is_low()
    }

    pub fn clear_display(&mut self) -> Result<&mut Self> {
        self.display.clear(BinaryColor::Off)
            .map_err(|e| anyhow!("Display clear error: {:?}", e))?;
        Ok(self)
    }

    pub fn flush_display(&mut self) -> Result<&mut Self> {
        self.display
            .flush()
            .map_err(|e| anyhow!("Final flush error: {:?}", e))?;
        Ok(self)
    }

    pub fn display_text(&mut self, text: &str, x_pos: i32, y_pos: i32) -> Result<()> {
        Text::new(text, Point::new(x_pos, y_pos), self.text_style)
            .draw(&mut self.display)
            .map_err(|e| anyhow!("Draw error: {:?}", e))?;

        self.flush_display()?;

        Ok(())
    }

}

pub struct BoardConfig {
    up_button_pin: AnyIOPin,
    down_button_pin: AnyIOPin,
    ok_button_pin: AnyIOPin,
    sda_pin: AnyIOPin,
    scl_pin: AnyIOPin,
    i2c: I2C0,
    i2c_config: I2cConfig,
}

impl BoardConfig {
    pub fn get_esp32c3_config() -> Result<Self> {
        esp_idf_svc::sys::link_patches();
        let peripherals = Peripherals::take()?;

        let config = BoardConfig {
            up_button_pin: peripherals.pins.gpio5.into(),
            down_button_pin: peripherals.pins.gpio6.into(),
            ok_button_pin: peripherals.pins.gpio7.into(),
            sda_pin: peripherals.pins.gpio8.into(),
            scl_pin: peripherals.pins.gpio9.into(),
            i2c: peripherals.i2c0,
            i2c_config: I2cConfig::new().baudrate(400u32.kHz().into())
        };

        Ok(config)
    }
}

pub struct BoardDisplayConfig<'a> {
    style: MonoTextStyle<'a, BinaryColor>,
    font: MonoFont<'a>,
    display_size: DisplaySize128x64,
    display_rotation: DisplayRotation
}

impl BoardDisplayConfig<'_> {

    pub fn get_ssd1306_config() -> Self {
        BoardDisplayConfig {
            style: MonoTextStyle::new(&FONT_6X10, BinaryColor::On).into(),
            font: FONT_6X10,
            display_size: DisplaySize128x64,
            display_rotation: DisplayRotation::Rotate0
        }
    }
}
