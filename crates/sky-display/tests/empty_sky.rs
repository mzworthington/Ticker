use matrix_display::Rgb8;
use sky_display::render_sky_frame;
use sky_protocol::SkyPayload;

#[test]
fn empty_sky_renders_a_fully_dark_matrix() {
    let frame = render_sky_frame(&SkyPayload::empty_sky(), 0);
    let lit = frame.iter().flatten().any(|pixel| *pixel != Rgb8::BLACK);
    assert!(!lit);
}
