use sky_esp::render_diagnostic_frame;
use ticker_pico::Rgb8;

#[test]
fn successful_poll_diagnostic_lights_pixels() {
    let frame = render_diagnostic_frame(true);
    assert!(frame.iter().flatten().any(|pixel| *pixel != Rgb8::BLACK));
}

#[test]
fn failed_poll_diagnostic_lights_pixels() {
    let frame = render_diagnostic_frame(false);
    assert!(frame.iter().flatten().any(|pixel| *pixel != Rgb8::BLACK));
}
