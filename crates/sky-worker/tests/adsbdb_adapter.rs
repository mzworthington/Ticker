use sky_worker::{adsbdb_lookup_url, parse_adsbdb_route};

#[test]
fn builds_adsbdb_aircraft_callsign_url() {
    assert_eq!(
        adsbdb_lookup_url("4007ef", "BAW2278"),
        "https://api.adsbdb.com/v0/aircraft/4007ef?callsign=BAW2278"
    );
}

#[test]
fn parses_adsbdb_route_airline_and_airports() {
    let body = r#"{
      "response": {
        "aircraft": {"icao_type": "B772", "registration": "G-YMMD"},
        "flightroute": {
          "airline": {"name": "British Airways", "icao": "BAW", "iata": "BA"},
          "origin": {"iata_code": "JFK", "name": "John F Kennedy"},
          "destination": {"iata_code": "LGW", "name": "London Gatwick"}
        }
      }
    }"#;
    let route = parse_adsbdb_route(body);
    assert!(route.is_ok());
    let route = route.ok();
    assert_eq!(
        route.as_ref().map(|row| row.destination_iata.as_str()),
        Some("LGW")
    );
    assert_eq!(
        route.as_ref().map(|row| row.airline_iata.as_str()),
        Some("BA")
    );
    assert_eq!(
        route.as_ref().map(|row| row.origin_iata.as_str()),
        Some("JFK")
    );
}
