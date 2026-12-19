use sky_worker::{adsb_fi_radius_url, adsb_lol_radius_url, parse_adsb_aircraft};

#[test]
fn builds_adsb_fi_radius_url_for_haywards_heath() {
    let url = adsb_fi_radius_url(51.0056, -0.1053, 10.0);
    assert_eq!(
        url,
        "https://opendata.adsb.fi/api/v3/lat/51.0056/lon/-0.1053/dist/10"
    );
}

#[test]
fn builds_adsb_lol_radius_url_for_haywards_heath() {
    let url = adsb_lol_radius_url(51.0056, -0.1053, 10.0);
    assert_eq!(
        url,
        "https://api.adsb.lol/v2/lat/51.0056/lon/-0.1053/dist/10"
    );
}

#[test]
fn parses_adsb_v2_aircraft_and_drops_ground_targets() {
    let body = r#"{
      "ac": [
        {"hex":"4007ef","flight":"BAW2278 ","r":"G-YMMD","t":"B772","alt_baro":15000,"lat":51.01,"lon":-0.11,"dst":4.2,"seen_pos":0.3},
        {"hex":"abc123","flight":"TAXI ","alt_baro":"ground","lat":51.00,"lon":-0.10,"dst":0.4,"seen_pos":0.1}
      ]
    }"#;
    let parsed = parse_adsb_aircraft(body);
    assert!(parsed.is_ok());
    let aircraft = parsed.unwrap_or_default();
    assert_eq!(aircraft.len(), 1);
    assert_eq!(aircraft.first().map(|row| row.hex.as_str()), Some("4007ef"));
    assert_eq!(
        aircraft.first().map(|row| row.callsign.as_str()),
        Some("BAW2278")
    );
    assert_eq!(
        aircraft.first().map(|row| row.type_icao.as_str()),
        Some("B772")
    );
}
