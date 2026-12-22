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
    let london_label_amber = frame.iter().take(24).any(|row| row.contains(&Rgb8::AMBER));
    let city_lit = frame
        .iter()
        .skip(16)
        .take(7)
        .any(|row| row.contains(&Rgb8::WHITE));
    assert!(!london_label_amber);
    assert!(city_lit);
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
    assert_eq!(min_x, 1);
    assert_eq!(min_y, 1);
}

#[test]
fn inbound_range_keeps_the_final_m_on_the_panel() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    // 4.2NM on the second row after the logo: origin x=14, M starts at x=38.
    let m_origin_x = 38;
    let lit_rows = (9..16)
        .filter(|&y| frame.get(y).and_then(|row| row.get(m_origin_x)).copied() == Some(Rgb8::WHITE))
        .count();
    assert_eq!(lit_rows, 7);
}

#[test]
fn inbound_type_paints_cyan_on_the_top_right() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    let type_lit = frame
        .iter()
        .take(8)
        .any(|row| row.iter().skip(47).any(|pixel| *pixel == Rgb8::CYAN));
    assert!(type_lit);
}

#[test]
fn inbound_altitude_paints_cyan_on_the_second_row_right() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    let altitude_lit = frame
        .iter()
        .skip(9)
        .take(7)
        .any(|row| row.iter().skip(47).any(|pixel| *pixel == Rgb8::CYAN));
    assert!(altitude_lit);
}

#[test]
fn manchester_city_paints_across_the_full_third_row() {
    let mut payload = SkyPayload::empty_sky();
    let mut sighting = AircraftSighting::example_inbound();
    sighting.destination_name = sky_protocol::Token::from_truncated("Manchester");
    let _ = payload.aircraft.push(sighting);
    let frame = render_sky_frame(&payload, 0);
    let far_city_lit = frame
        .iter()
        .skip(16)
        .take(7)
        .any(|row| row.iter().skip(54).any(|pixel| *pixel == Rgb8::WHITE));
    assert!(far_city_lit);
}

#[test]
fn cycle_count_paints_cyan_on_the_bottom_right() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let mut second = AircraftSighting::example_inbound();
    second.callsign = sky_protocol::Token::from_truncated("EZY2");
    let _ = payload.aircraft.push(second);
    let mut third = AircraftSighting::example_inbound();
    third.callsign = sky_protocol::Token::from_truncated("RYR3");
    let _ = payload.aircraft.push(third);
    let frame = render_sky_frame(&payload, 0);
    let count_lit = frame.iter().skip(24).take(7).any(|row| {
        row.iter()
            .skip(43)
            .take(9)
            .any(|pixel| *pixel == Rgb8::CYAN)
    });
    let countdown_overwritten = frame
        .iter()
        .skip(24)
        .take(7)
        .any(|row| row.iter().skip(53).any(|pixel| *pixel == Rgb8::CYAN));
    assert!(count_lit);
    assert!(!countdown_overwritten);
}

#[test]
fn dwell_ticker_bar_shrinks_as_the_page_runs_out() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let start = render_sky_frame(&payload, 0);
    let later = render_sky_frame(&payload, 3);
    let amber_at = |frame: &matrix_display::FrameBuffer| {
        frame
            .iter()
            .flatten()
            .filter(|pixel| **pixel == Rgb8::AMBER)
            .count()
    };
    assert!(amber_at(&start) > amber_at(&later));
    assert!(amber_at(&later) > 0);
}

#[test]
fn dwell_countdown_paints_amber_seconds_on_the_bottom_row() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    let countdown_lit = frame
        .iter()
        .skip(24)
        .take(7)
        .any(|row| row.iter().skip(52).any(|pixel| *pixel == Rgb8::AMBER));
    assert!(countdown_lit);
}

#[test]
fn dwell_countdown_changes_when_the_next_second_starts() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let start = render_sky_frame(&payload, 0);
    let later = render_sky_frame(&payload, 1);
    let countdown_pixels = |frame: &matrix_display::FrameBuffer| {
        frame
            .iter()
            .skip(24)
            .take(7)
            .flat_map(|row| row.iter().skip(52).copied())
            .collect::<Vec<_>>()
    };
    assert_ne!(countdown_pixels(&start), countdown_pixels(&later));
}
