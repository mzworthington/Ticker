use sky_protocol::{display_lines, AircraftSighting, LondonDirection};

#[test]
fn inbound_sighting_formats_destination_and_direction() {
    let sighting = AircraftSighting::example_inbound();
    let lines = display_lines(&sighting);
    assert_eq!(lines.airline.as_str(), "BA");
    assert_eq!(lines.aircraft_type.as_str(), "B772");
    assert_eq!(lines.route.as_str(), "TO LGW IN");
    assert_eq!(lines.range.as_str(), "4.2NM");
    assert_eq!(sighting.london, LondonDirection::Inbound);
}
