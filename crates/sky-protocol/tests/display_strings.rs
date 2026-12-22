use sky_protocol::{display_lines, AircraftSighting, LondonDirection};

#[test]
fn inbound_sighting_formats_destination_and_direction() {
    let sighting = AircraftSighting::example_inbound();
    let lines = display_lines(&sighting);
    assert_eq!(lines.airline.as_str(), "BA");
    assert_eq!(lines.aircraft_type.as_str(), "777");
    assert_eq!(lines.city.as_str(), "GATWICK");
    assert_eq!(lines.route.as_str(), "JFK-LGW");
    assert_eq!(lines.range.as_str(), "4.2NM");
    assert_eq!(lines.altitude.as_str(), "15K");
    assert_eq!(sighting.london, LondonDirection::Inbound);
}

#[test]
fn london_prefix_drops_so_gatwick_fits_the_city_row() {
    let mut sighting = AircraftSighting::example_inbound();
    sighting.destination_name = sky_protocol::Token::from_truncated("London Gatwick");
    let lines = display_lines(&sighting);
    assert_eq!(lines.city.as_str(), "GATWICK");
}

#[test]
fn ten_nm_range_drops_the_decimal_so_the_string_stays_five_glyphs() {
    let mut sighting = AircraftSighting::example_inbound();
    sighting.distance_nm = 10.0;
    let lines = display_lines(&sighting);
    assert_eq!(lines.range.as_str(), "10NM");
}

#[test]
fn manchester_keeps_all_ten_letters_on_the_city_row() {
    let mut sighting = AircraftSighting::example_inbound();
    sighting.destination_name = sky_protocol::Token::from_truncated("Manchester");
    let lines = display_lines(&sighting);
    assert_eq!(lines.city.as_str(), "MANCHESTER");
}
