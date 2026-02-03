use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::prelude::*;
use esp_idf_hal::uart::{UartConfig, UartDriver};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306, mode::BufferedGraphicsMode};
use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
};

mod wallet;
mod stellar;
mod commands;
mod storage;
mod display;

use wallet::Wallet;
use commands::{Command, Response};

fn main() {
    esp_idf_sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let p = Peripherals::take().unwrap();

    let uart = UartDriver::new(
        p.uart0,
        p.pins.gpio1,
        p.pins.gpio3,
        Option::<esp_idf_hal::gpio::Gpio0>::None,
        Option::<esp_idf_hal::gpio::Gpio0>::None,
        &UartConfig::default().baudrate(Hertz(115200)),
    ).expect("uart fucked");

    let i2c = I2cDriver::new(
        p.i2c0,
        p.pins.gpio32,
        p.pins.gpio33,
        &I2cConfig::new().baudrate(400.kHz().into()),
    ).expect("i2c fucked");

    let interface = I2CDisplayInterface::new(i2c);
    let mut disp = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    disp.init().ok();

    let mut btn_confirm = PinDriver::input(p.pins.gpio25).unwrap();
    let mut btn_reject = PinDriver::input(p.pins.gpio12).unwrap();
    btn_confirm.set_pull(Pull::Up).unwrap();
    btn_reject.set_pull(Pull::Up).unwrap();

    let wallet = Wallet::load_or_create();

    // show startup screen
    disp.clear(BinaryColor::Off).ok();
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    Text::new("WALLET READY", Point::new(0, 10), style).draw(&mut disp).ok();
    Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(&mut disp).ok();
    disp.flush().ok();

    let mut buf = [0u8; 2048];
    let mut buf_idx = 0;

    loop {
        let mut byte = [0u8; 1];
        if uart.read(&mut byte, 0).unwrap_or(0) > 0 {
            if byte[0] == b'\n' || byte[0] == b'\r' {
                if buf_idx > 0 {
                    if let Ok(cmd_str) = core::str::from_utf8(&buf[..buf_idx]) {
                        let cmd_str = cmd_str.trim();
                        let resp = handle_cmd(cmd_str, &wallet, &mut disp, &mut btn_confirm, &mut btn_reject);
                        let resp_json = serde_json::to_string(&resp).unwrap_or("{}".into());
                        uart.write(resp_json.as_bytes()).ok();
                        uart.write(b"\n").ok();
                    }
                    buf_idx = 0;
                }
            } else if buf_idx < buf.len() {
                buf[buf_idx] = byte[0];
                buf_idx += 1;
            }
        }
        FreeRtos::delay_ms(5);
    }
}

type Display = Ssd1306<I2CInterface<I2cDriver<'static>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>;

fn handle_cmd<C, R>(
    cmd_str: &str,
    wallet: &Wallet,
    disp: &mut Display,
    btn_confirm: &mut C,
    btn_reject: &mut R,
) -> Response
where
    C: embedded_hal::digital::InputPin,
    R: embedded_hal::digital::InputPin,
{
    let cmd: Command = match serde_json::from_str(cmd_str) {
        Ok(c) => c,
        Err(_) => return Response::error("json parse failed"),
    };

    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    match cmd {
        Command::Ping => {
            disp.clear(BinaryColor::Off).ok();
            Text::new("CONNECTED", Point::new(0, 10), style).draw(disp).ok();
            Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
            disp.flush().ok();
            Response::pong()
        }

        Command::GetPublicKey => {
            disp.clear(BinaryColor::Off).ok();
            Text::new("WALLET READY", Point::new(0, 10), style).draw(disp).ok();
            Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
            disp.flush().ok();
            Response::public_key(&wallet.get_public_key())
        }

        Command::Sign { tx, chain } => {
            disp.clear(BinaryColor::Off).ok();
            Text::new("CONFIRM TX?", Point::new(0, 10), style).draw(disp).ok();
            Text::new(&format!("{} tx", chain), Point::new(0, 24), style).draw(disp).ok();
            Text::new("[CONFIRM]  [REJECT]", Point::new(0, 54), style).draw(disp).ok();
            disp.flush().ok();

            loop {
                if btn_confirm.is_low().unwrap_or(false) {
                    FreeRtos::delay_ms(50);
                    let sig = wallet.sign(&tx, &chain);

                    disp.clear(BinaryColor::Off).ok();
                    Text::new("SIGNED OK", Point::new(0, 10), style).draw(disp).ok();
                    disp.flush().ok();
                    FreeRtos::delay_ms(500);

                    // back to ready
                    disp.clear(BinaryColor::Off).ok();
                    Text::new("WALLET READY", Point::new(0, 10), style).draw(disp).ok();
                    Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
                    disp.flush().ok();

                    return Response::signature(&sig);
                }
                if btn_reject.is_low().unwrap_or(false) {
                    FreeRtos::delay_ms(50);

                    disp.clear(BinaryColor::Off).ok();
                    Text::new("REJECTED", Point::new(0, 10), style).draw(disp).ok();
                    disp.flush().ok();
                    FreeRtos::delay_ms(500);

                    // back to ready
                    disp.clear(BinaryColor::Off).ok();
                    Text::new("WALLET READY", Point::new(0, 10), style).draw(disp).ok();
                    Text::new(&wallet.get_short_address(), Point::new(0, 24), style).draw(disp).ok();
                    disp.flush().ok();

                    return Response::error("user rejected");
                }
                FreeRtos::delay_ms(10);
            }
        }
    }
}
