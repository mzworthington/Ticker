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
fn inbound_spotter_paints_city_without_a_london_label() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    let amber_lit = frame.iter().any(|row| row.contains(&Rgb8::AMBER));
    let city_lit = frame
        .iter()
        .skip(16)
        .take(7)
        .any(|row| row.contains(&Rgb8::WHITE));
    let altitude_lit = frame
        .get(24)
        .is_some_and(|row| row.iter().skip(52).any(|pixel| *pixel == Rgb8::CYAN));
    assert!(!amber_lit);
    assert!(city_lit);
    assert!(altitude_lit);
}

#[test]
fn inbound_logo_keeps_the_same_inset_from_the_top_and_left() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    let mut min_x = usize::MAX;
    let mut min_y = usize::MAX;
    for (y, row) in frame.iter().enumerate().take(16) {
        for (x, pixel) in row.iter().enumerate().take(16) {
            if *pixel != Rgb8::BLACK {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
            }
        }
    }
    assert_eq!(min_x, min_y);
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
