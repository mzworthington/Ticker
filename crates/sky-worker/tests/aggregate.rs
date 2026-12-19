use sky_protocol::LondonDirection;
use sky_worker::{aggregate_sky_payload, AdsbAircraft, AdsbdbRoute};
use std::collections::HashMap;

fn baw() -> AdsbAircraft {
    AdsbAircraft {
        hex: "4007ef".to_owned(),
        callsign: "BAW2278".to_owned(),
        registration: "G-YMMD".to_owned(),
        type_icao: "B772".to_owned(),
        altitude_ft: 15000,
        lat: 51.01,
        lon: -0.11,
        distance_nm: 4.2,
        seen_pos_s: 0.3,
        on_ground: false,
    }
}

#[test]
fn aggregates_enriched_inbound_gatwick_as_nearest_sighting() {
    let mut routes = HashMap::new();
    routes.insert(
        "BAW2278".to_owned(),
        AdsbdbRoute {
            airline_name: "British Airways".to_owned(),
            airline_icao: "BAW".to_owned(),
            airline_iata: "BA".to_owned(),
            origin_iata: "JFK".to_owned(),
            origin_name: "John F Kennedy".to_owned(),
            destination_iata: "LGW".to_owned(),
            destination_name: "London Gatwick".to_owned(),
            type_icao: "B772".to_owned(),
            registration: "G-YMMD".to_owned(),
        },
    );
    let payload = aggregate_sky_payload(&[baw()], &routes, 51.0056, -0.1053, 10.0);
    assert!(payload.feed_ok);
    assert_eq!(payload.aircraft.len(), 1);
    let sighting = payload.aircraft.first();
    assert_eq!(sighting.map(|row| row.callsign.as_str()), Some("BAW2278"));
    assert_eq!(
        sighting.map(|row| row.destination_iata.as_str()),
        Some("LGW")
    );
    assert_eq!(
        sighting.map(|row| row.london),
        Some(LondonDirection::Inbound)
    );
    assert_eq!(sighting.map(|row| row.logo_id.as_str()), Some("BA"));
}

#[test]
fn keeps_only_the_nearest_three_aircraft_on_the_payload() {
    let aircraft = (0_u8..5)
        .map(|index| AdsbAircraft {
            hex: format!("aa000{index}"),
            callsign: format!("EZY{index}"),
            registration: String::new(),
            type_icao: "A320".to_owned(),
            altitude_ft: 8000,
            lat: 51.01,
            lon: -0.11,
            distance_nm: 1.0 + f32::from(index),
            seen_pos_s: 0.2,
            on_ground: false,
        })
        .collect::<Vec<_>>();
    let payload = aggregate_sky_payload(&aircraft, &HashMap::new(), 51.0056, -0.1053, 10.0);
    assert_eq!(payload.aircraft.len(), 3);
    assert_eq!(
        payload.aircraft.first().map(|row| row.hex.as_str()),
        Some("aa0000")
    );
}

#[test]
fn route_miss_keeps_type_and_marks_destination_unknown() {
    let payload = aggregate_sky_payload(&[baw()], &HashMap::new(), 51.0056, -0.1053, 10.0);
    let sighting = payload.aircraft.first();
    assert_eq!(sighting.map(|row| row.type_icao.as_str()), Some("B772"));
    assert_eq!(
        sighting.map(|row| row.destination_iata.as_str()),
        Some("UNK")
    );
    assert_eq!(
        sighting.map(|row| row.london),
        Some(LondonDirection::Unknown)
    );
    assert_eq!(sighting.map(|row| row.airline_icao.as_str()), Some("BAW"));
}
