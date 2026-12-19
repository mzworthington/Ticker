#![no_std]

pub const EDGE_URL: &str = "https://thameslink-ticker.mzworthington.co.uk/";
pub const USER_AGENT: &str = "thameslink-ticker-esp/0.1";

pub use matrix_esp::{
    elegoo_esp32_wroom_pins, gpio_is_safe_esp32_output, paint_frame, Esp32Hub75Pins, PanelPixels,
};
