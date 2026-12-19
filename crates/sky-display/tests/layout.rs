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

#[test]
fn inbound_range_keeps_the_final_m_on_the_panel() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    // Right-aligned 4.2NM on the airline row: M starts at x=59 and is 5 px wide.
    let m_origin_x = 59;
    let lit_rows = (1..8)
        .filter(|&y| frame.get(y).and_then(|row| row.get(m_origin_x)).copied() == Some(Rgb8::WHITE))
        .count();
    assert_eq!(lit_rows, 7);
}
