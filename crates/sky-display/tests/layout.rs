use matrix_display::Rgb8;
use sky_display::render_sky_frame;
use sky_protocol::{AircraftSighting, SkyPayload};

#[test]
fn inbound_sighting_lights_the_logo_cell_and_text_bands() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    let logo_lit = frame
        .iter()
        .take(16)
        .any(|row| row.iter().take(16).any(|pixel| *pixel != Rgb8::BLACK));
    let text_lit = frame
        .iter()
        .any(|row| row.iter().skip(16).any(|pixel| *pixel != Rgb8::BLACK));
    assert!(logo_lit);
    assert!(text_lit);
}
