#![no_std]

pub const EDGE_URL: &str = "https://thameslink-ticker.mzworthington.co.uk/";
pub const USER_AGENT: &str = "thameslink-ticker-esp/0.1";

use ticker_pico::{FrameBuffer, Rgb8, FRAME_HEIGHT, FRAME_WIDTH};

pub trait PanelPixels {
    fn clear(&mut self);
    fn set_rgb(&mut self, x: usize, y: usize, color: Rgb8);
}

pub fn paint_frame(frame: &FrameBuffer, panel: &mut impl PanelPixels) {
    panel.clear();
    for y in 0..FRAME_HEIGHT {
        for x in 0..FRAME_WIDTH {
            let color = frame
                .get(y)
                .and_then(|row| row.get(x))
                .copied()
                .unwrap_or(Rgb8::BLACK);
            if color != Rgb8::BLACK {
                panel.set_rgb(x, y, color);
            }
        }
    }
}

/// HUB75 and diagnostic-button GPIOs for the ELEGOO ESP32-WROOM-32 USB-C board.
///
/// `addr4` is driven so the I2S panel driver has a pin, and left unconnected
/// on a 1/16-scan 64×32 panel (HUB75 `E`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Esp32Hub75Pins {
    pub r1: u8,
    pub g1: u8,
    pub b1: u8,
    pub r2: u8,
    pub g2: u8,
    pub b2: u8,
    pub addr0: u8,
    pub addr1: u8,
    pub addr2: u8,
    pub addr3: u8,
    pub addr4: u8,
    pub clock: u8,
    pub latch: u8,
    pub blank: u8,
    pub button: u8,
}

#[must_use]
pub const fn elegoo_esp32_wroom_pins() -> Esp32Hub75Pins {
    Esp32Hub75Pins {
        r1: 25,
        g1: 26,
        b1: 27,
        r2: 14,
        g2: 13,
        b2: 21,
        addr0: 23,
        addr1: 22,
        addr2: 19,
        addr3: 18,
        addr4: 32,
        clock: 5,
        latch: 17,
        blank: 16,
        button: 4,
    }
}

/// Output-capable GPIOs that are not SPI flash, UART0, or boot straps on ESP32-WROOM-32.
#[must_use]
pub const fn gpio_is_safe_esp32_output(gpio: u8) -> bool {
    matches!(
        gpio,
        4 | 5 | 13 | 14 | 16 | 17 | 18 | 19 | 21 | 22 | 23 | 25 | 26 | 27 | 32 | 33
    )
}
