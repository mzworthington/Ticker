use matrix_display::{Rgb8, FRAME_HEIGHT, FRAME_WIDTH};
use ticker_esp::{paint_frame, PanelPixels};
use ticker_pico::{render_frame, BorderStyle, DisplayLine, DisplayState};

struct RecordingPanel {
    pixels: [[Rgb8; FRAME_WIDTH]; FRAME_HEIGHT],
    cleared: bool,
}

impl RecordingPanel {
    const fn new() -> Self {
        Self {
            pixels: [[Rgb8::WHITE; FRAME_WIDTH]; FRAME_HEIGHT],
            cleared: false,
        }
    }
}

impl PanelPixels for RecordingPanel {
    fn clear(&mut self) {
        self.pixels = [[Rgb8::BLACK; FRAME_WIDTH]; FRAME_HEIGHT];
        self.cleared = true;
    }

    fn set_rgb(&mut self, x: usize, y: usize, color: Rgb8) {
        if let Some(row) = self.pixels.get_mut(y) {
            if let Some(pixel) = row.get_mut(x) {
                *pixel = color;
            }
        }
    }
}

#[test]
fn paint_frame_copies_the_rendered_matrix_and_clears_first() {
    let mut panel = RecordingPanel::new();
    paint_frame(&render_frame(&DisplayState::blank()), &mut panel);
    assert!(panel.cleared);
    assert!(panel
        .pixels
        .iter()
        .flatten()
        .all(|pixel| *pixel == Rgb8::BLACK));

    let bordered = DisplayState {
        border: Some(BorderStyle {
            width_px: 1,
            color: Rgb8::CRIMSON,
        }),
        line1: DisplayLine::empty(),
        line2: DisplayLine::empty(),
        weather_summary: None,
    };
    paint_frame(&render_frame(&bordered), &mut panel);
    assert_eq!(panel.pixels[0][0], Rgb8::CRIMSON);
    assert_eq!(panel.pixels[1][1], Rgb8::BLACK);
}
