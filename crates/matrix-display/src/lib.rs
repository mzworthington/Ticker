#![no_std]

mod font;

pub use font::{glyph_5x7, Glyph5x7};

pub const FRAME_WIDTH: usize = 64;
pub const FRAME_HEIGHT: usize = 32;

pub type FrameBuffer = [[Rgb8; FRAME_WIDTH]; FRAME_HEIGHT];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb8 {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const AMBER: Self = Self {
        r: 255,
        g: 140,
        b: 0,
    };
    pub const CRIMSON: Self = Self {
        r: 220,
        g: 20,
        b: 60,
    };
    pub const DODGER_BLUE: Self = Self {
        r: 30,
        g: 144,
        b: 255,
    };
    pub const CLOUD: Self = Self {
        r: 195,
        g: 210,
        b: 230,
    };
    pub const CYAN: Self = Self {
        r: 120,
        g: 220,
        b: 255,
    };
    pub const WHITE: Self = Self {
        r: 242,
        g: 244,
        b: 248,
    };
}
