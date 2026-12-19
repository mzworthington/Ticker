use sky_esp::render_sky_frame;
use sky_protocol::SkyPayload;
use ticker_pico::Rgb8;

#[test]
fn empty_sky_renders_a_fully_dark_matrix() {
    let frame = render_sky_frame(&SkyPayload::empty_sky(), 0);
    let lit = frame.iter().flatten().any(|pixel| *pixel != Rgb8::BLACK);
    assert!(!lit);
}
