#![no_std]

mod logos;

use matrix_display::{FrameBuffer, Rgb8, FRAME_HEIGHT, FRAME_WIDTH};
use sky_protocol::{cycle_index, display_lines, london_label, SkyPayload};

use logos::{logo_sprite, LOGO_SIZE};

pub const EDGE_URL: &str = "https://sky-ticker.mzworthington.co.uk/";
pub const USER_AGENT: &str = "sky-ticker-esp/0.1";
pub const POLL_INTERVAL_SECS: u64 = 5;

pub use matrix_esp::{elegoo_esp32_wroom_pins, paint_frame, Esp32Hub75Pins, PanelPixels};

#[must_use]
pub fn logo_resolves(logo_id: &str) -> bool {
    logos::logo_sprite(logo_id).is_some()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkyPollError {
    Transport,
    Unauthorized,
    Decode,
}

pub fn decode_sky_response(status: u16, body: &[u8]) -> Result<SkyPayload, SkyPollError> {
    match status {
        200 => {}
        401 => return Err(SkyPollError::Unauthorized),
        _ => return Err(SkyPollError::Transport),
    }
    serde_json_core::from_slice::<SkyPayload>(body)
        .map(|(payload, _)| payload)
        .map_err(|_| SkyPollError::Decode)
}

const GLYPH_WIDTH: usize = 5;
const GLYPH_ADVANCE: usize = 6;

#[must_use]
pub fn render_sky_frame(payload: &SkyPayload, elapsed_secs: u32) -> FrameBuffer {
    let mut frame = [[Rgb8::BLACK; FRAME_WIDTH]; FRAME_HEIGHT];
    if !payload.feed_ok {
        draw_text(&mut frame, "NO DATA", 8, 12, Rgb8::CRIMSON);
        return frame;
    }
    if payload.is_empty_sky() {
        return frame;
    }
    let index = cycle_index(elapsed_secs, payload.aircraft.len());
    let Some(sighting) = payload.aircraft.get(index) else {
        return frame;
    };
    paint_logo(&mut frame, sighting.logo_id.as_str());
    let lines = display_lines(sighting);
    draw_text(&mut frame, lines.airline.as_str(), 18, 1, Rgb8::WHITE);
    draw_text(&mut frame, lines.aircraft_type.as_str(), 18, 9, Rgb8::CYAN);
    draw_text(&mut frame, lines.route.as_str(), 1, 18, Rgb8::WHITE);
    draw_text(
        &mut frame,
        london_label(sighting.london),
        1,
        25,
        Rgb8::AMBER,
    );
    draw_text(&mut frame, lines.range.as_str(), 40, 25, Rgb8::WHITE);
    frame
}

#[must_use]
pub fn render_diagnostic_frame(last_poll_ok: bool) -> FrameBuffer {
    let mut frame = [[Rgb8::BLACK; FRAME_WIDTH]; FRAME_HEIGHT];
    if last_poll_ok {
        draw_text(&mut frame, "ALL CLEAR", 4, 12, Rgb8::AMBER);
    } else {
        draw_text(&mut frame, "AUTH/NET", 8, 12, Rgb8::CRIMSON);
    }
    frame
}

fn paint_logo(frame: &mut FrameBuffer, logo_id: &str) {
    if let Some(sprite) = logo_sprite(logo_id) {
        for y in 0..LOGO_SIZE {
            for x in 0..LOGO_SIZE {
                if let Some(color) = sprite.get(y * LOGO_SIZE + x) {
                    set_pixel(frame, x, y, *color);
                }
            }
        }
        return;
    }
    draw_text(frame, logo_id, 1, 4, Rgb8::WHITE);
}

fn draw_text(frame: &mut FrameBuffer, text: &str, origin_x: usize, origin_y: usize, color: Rgb8) {
    for (index, ch) in text.bytes().enumerate() {
        let glyph = glyph_5x7(ch);
        let x0 = origin_x.saturating_add(index.saturating_mul(GLYPH_ADVANCE));
        for (col, bits) in glyph.iter().enumerate() {
            for row in 0..7 {
                if bits & (1 << row) != 0 {
                    set_pixel(
                        frame,
                        x0.saturating_add(col),
                        origin_y.saturating_add(row),
                        color,
                    );
                }
            }
        }
        let _ = GLYPH_WIDTH;
    }
}

fn set_pixel(frame: &mut FrameBuffer, x: usize, y: usize, color: Rgb8) {
    if let Some(row) = frame.get_mut(y) {
        if let Some(pixel) = row.get_mut(x) {
            *pixel = color;
        }
    }
}

const fn glyph_5x7(ch: u8) -> [u8; 5] {
    match ch {
        b'0' => [0x3E, 0x51, 0x49, 0x45, 0x3E],
        b'1' => [0x00, 0x42, 0x7F, 0x40, 0x00],
        b'2' => [0x42, 0x61, 0x51, 0x49, 0x46],
        b'3' => [0x21, 0x41, 0x45, 0x4B, 0x31],
        b'4' => [0x18, 0x14, 0x12, 0x7F, 0x10],
        b'5' => [0x27, 0x45, 0x45, 0x45, 0x39],
        b'6' => [0x3C, 0x4A, 0x49, 0x49, 0x30],
        b'7' => [0x01, 0x71, 0x09, 0x05, 0x03],
        b'8' => [0x36, 0x49, 0x49, 0x49, 0x36],
        b'9' => [0x06, 0x49, 0x49, 0x29, 0x1E],
        b'.' => [0x00, 0x60, 0x60, 0x00, 0x00],
        b'A' | b'a' => [0x7E, 0x11, 0x11, 0x11, 0x7E],
        b'B' | b'b' => [0x7F, 0x49, 0x49, 0x49, 0x36],
        b'C' | b'c' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        b'D' | b'd' => [0x7F, 0x41, 0x41, 0x22, 0x1C],
        b'E' | b'e' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        b'F' | b'f' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        b'G' | b'g' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        b'H' | b'h' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        b'I' | b'i' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        b'J' | b'j' => [0x20, 0x40, 0x41, 0x3F, 0x01],
        b'K' | b'k' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        b'L' | b'l' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        b'M' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        b'N' | b'n' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        b'O' | b'o' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        b'P' | b'p' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        b'Q' | b'q' => [0x3E, 0x41, 0x51, 0x21, 0x5E],
        b'R' | b'r' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        b'S' | b's' => [0x46, 0x49, 0x49, 0x49, 0x31],
        b'T' | b't' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        b'U' | b'u' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        b'V' | b'v' => [0x1F, 0x20, 0x40, 0x20, 0x1F],
        b'W' | b'w' => [0x3F, 0x40, 0x38, 0x40, 0x3F],
        b'X' | b'x' => [0x63, 0x14, 0x08, 0x14, 0x63],
        b'Y' | b'y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        b'Z' | b'z' => [0x61, 0x51, 0x49, 0x45, 0x43],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00],
    }
}
