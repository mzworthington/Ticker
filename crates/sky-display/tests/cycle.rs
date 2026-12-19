use sky_display::render_sky_frame;
use sky_protocol::{AircraftSighting, SkyPayload, Token};

fn sighting(callsign: &str, logo: &str) -> AircraftSighting {
    let mut row = AircraftSighting::example_inbound();
    row.callsign = Token::from_truncated(callsign);
    row.logo_id = Token::from_truncated(logo);
    row.airline_iata = Token::from_truncated(logo);
    row
}

#[test]
fn cycle_advances_to_the_next_aircraft_after_four_seconds() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(sighting("BAW1", "BA"));
    let _ = payload.aircraft.push(sighting("EZY2", "U2"));
    let first = render_sky_frame(&payload, 0);
    let second = render_sky_frame(&payload, 4);
    assert_ne!(first, second);
}
