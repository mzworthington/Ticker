#![no_std]

mod logos;

use matrix_display::{glyph_5x7, FrameBuffer, Rgb8, FRAME_HEIGHT, FRAME_WIDTH};
use sky_protocol::{cycle_index, display_lines, SkyPayload};

use logos::{logo_sprite, LOGO_SIZE};

pub const EDGE_URL: &str = "https://sky-ticker.mzworthington.co.uk/";
pub const POLL_INTERVAL_SECS: u64 = 5;
pub const CYCLE_DWELL_SECS: u32 = 4;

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
    let text_x = LOGO_SIZE.saturating_add(2);
    draw_text(&mut frame, lines.airline.as_str(), text_x, 1, Rgb8::WHITE);
    draw_text(
        &mut frame,
        lines.range.as_str(),
        right_aligned_origin(lines.range.as_str()),
        1,
        Rgb8::WHITE,
    );
    draw_text(
        &mut frame,
        lines.aircraft_type.as_str(),
        text_x,
        9,
        Rgb8::CYAN,
    );
    draw_text(&mut frame, lines.city.as_str(), 1, 16, Rgb8::WHITE);
    draw_text(&mut frame, lines.route.as_str(), 1, 24, Rgb8::WHITE);
    draw_text(
        &mut frame,
        lines.altitude.as_str(),
        right_aligned_origin(lines.altitude.as_str()),
        24,
        Rgb8::CYAN,
    );
    frame
}

const fn text_width(text: &str) -> usize {
    let glyphs = text.len();
    if glyphs == 0 {
        0
    } else {
        glyphs
            .saturating_sub(1)
            .saturating_mul(GLYPH_ADVANCE)
            .saturating_add(5)
    }
}

const fn right_aligned_origin(text: &str) -> usize {
    FRAME_WIDTH.saturating_sub(text_width(text))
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
    }
}

fn set_pixel(frame: &mut FrameBuffer, x: usize, y: usize, color: Rgb8) {
    if let Some(row) = frame.get_mut(y) {
        if let Some(pixel) = row.get_mut(x) {
            *pixel = color;
        }
    }
}
