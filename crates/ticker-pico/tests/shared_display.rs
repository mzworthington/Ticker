use ticker_pico::{FrameBuffer, Rgb8, FRAME_HEIGHT, FRAME_WIDTH};

#[test]
fn blank_framebuffer_is_sixty_four_by_thirty_two_black_pixels() {
    let frame: FrameBuffer = [[Rgb8::BLACK; FRAME_WIDTH]; FRAME_HEIGHT];
    assert_eq!(FRAME_WIDTH, 64);
    assert_eq!(FRAME_HEIGHT, 32);
    assert!(frame.iter().flatten().all(|pixel| *pixel == Rgb8::BLACK));
}
