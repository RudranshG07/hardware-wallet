use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::prelude::*;
use esp_idf_hal::uart::{UartConfig, UartDriver};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
};
use embedded_hal::digital::InputPin as EmbeddedInputPin;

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

    log::info!("[BOOT] starting...");

    let p = Peripherals::take().unwrap();

    // uart0 for USB serial comms
    let uart = UartDriver::new(
        p.uart0,
        p.pins.gpio1, // TX
        p.pins.gpio3, // RX
        Option::<esp_idf_hal::gpio::Gpio0>::None,
        Option::<esp_idf_hal::gpio::Gpio0>::None,
        &UartConfig::default().baudrate(Hertz(115200)),
    ).expect("uart init failed");

    // i2c for the tiny ass oled
    let i2c = I2cDriver::new(
        p.i2c0,
        p.pins.gpio21,
        p.pins.gpio22,
        &I2cConfig::new().baudrate(400.kHz().into()),
    ).expect("i2c broke af");

    let interface = I2CDisplayInterface::new(i2c);
    let mut disp = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    let _ = disp.init();

    // buttons - gpio15=confirm, gpio16=reject
    let mut btn_confirm = PinDriver::input(p.pins.gpio15).unwrap();
    let mut btn_reject = PinDriver::input(p.pins.gpio16).unwrap();
    btn_confirm.set_pull(Pull::Up).unwrap();
    btn_reject.set_pull(Pull::Up).unwrap();

    log::info!("[BOOT] peripherals ok");

    let mut wallet = Wallet::load_or_create();

    log::info!("[BOOT] wallet ready: {}", wallet.get_short_address());

    show_text(&mut disp, "WALLET READY");
    show_text_line2(&mut disp, &wallet.get_short_address());

    let mut buf = [0u8; 2048];
    let mut buf_idx = 0;

    log::info!("[BOOT] entering main loop");

    loop {
        let mut byte = [0u8; 1];
        if uart.read(&mut byte, 0).unwrap_or(0) > 0 {
            if byte[0] == b'\n' || byte[0] == b'\r' {
                if buf_idx > 0 {
                    if let Ok(cmd_str) = core::str::from_utf8(&buf[..buf_idx]) {
                        let cmd_str = cmd_str.trim();
                        let resp = handle_cmd(cmd_str, &mut wallet, &mut disp, &mut btn_confirm, &mut btn_reject);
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

fn handle_cmd<D, C, R>(
    cmd_str: &str,
    wallet: &mut Wallet,
    disp: &mut D,
    btn_confirm: &mut C,
    btn_reject: &mut R,
) -> Response
where
    D: DrawTarget<Color = BinaryColor>,
    C: EmbeddedInputPin,
    R: EmbeddedInputPin,
{
    let cmd: Command = match serde_json::from_str(cmd_str) {
        Ok(c) => c,
        Err(_) => return Response::error("json parse failed bruv"),
    };

    match cmd {
        Command::Ping => Response::pong(),

        Command::GetPublicKey => Response::public_key(&wallet.get_public_key()),

        Command::Sign { tx, chain } => {
            // show confirm prompt
            show_text(disp, "CONFIRM TX?");
            show_text_line2(disp, &format!("{} tx", chain));

            // wait for button press
            loop {
                if btn_confirm.is_low().unwrap_or(false) {
                    FreeRtos::delay_ms(50);
                    let sig = wallet.sign(&tx, &chain);
                    show_text(disp, "SIGNED");
                    FreeRtos::delay_ms(500);
                    return Response::signature(&sig);
                }
                if btn_reject.is_low().unwrap_or(false) {
                    FreeRtos::delay_ms(50);
                    show_text(disp, "REJECTED");
                    FreeRtos::delay_ms(500);
                    return Response::error("user said nope");
                }
                FreeRtos::delay_ms(10);
            }
        }
    }
}

fn show_text<D: DrawTarget<Color = BinaryColor>>(disp: &mut D, msg: &str) {
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    disp.clear(BinaryColor::Off).ok();
    Text::new(msg, Point::new(0, 10), style).draw(disp).ok();
}

fn show_text_line2<D: DrawTarget<Color = BinaryColor>>(disp: &mut D, msg: &str) {
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    Text::new(msg, Point::new(0, 24), style).draw(disp).ok();
}

fn show_tx<D: DrawTarget<Color = BinaryColor>>(disp: &mut D, info: &stellar::TxInfo) {
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    disp.clear(BinaryColor::Off).ok();
    Text::new(&info.operation, Point::new(0, 10), style).draw(disp).ok();
    Text::new(&info.amount, Point::new(0, 22), style).draw(disp).ok();
    Text::new(&info.destination_short, Point::new(0, 34), style).draw(disp).ok();
    Text::new("[OK]      [CANCEL]", Point::new(0, 54), style).draw(disp).ok();
}
