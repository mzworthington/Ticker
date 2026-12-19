use std::cell::Cell;

use sky_worker::{build_live_snapshot, AdsbSource, FetchError};

struct FixtureSource {
    fi_calls: Cell<u32>,
}

impl AdsbSource for FixtureSource {
    fn fetch_adsb_fi(&self) -> Result<String, FetchError> {
        self.fi_calls.set(self.fi_calls.get() + 1);
        Ok(r#"{
          "ac": [
            {"hex":"4007ef","flight":"BAW2278 ","r":"G-YMMD","t":"B772","alt_baro":15000,"lat":51.01,"lon":-0.11,"dst":4.2,"seen_pos":0.3}
          ]
        }"#
        .to_owned())
    }

    fn fetch_adsb_lol(&self) -> Result<String, FetchError> {
        Err(FetchError::Transport)
    }

    fn fetch_route(&self, _hex: &str, _callsign: &str) -> Result<String, FetchError> {
        Ok(r#"{
          "response": {
            "aircraft": {"icao_type": "B772", "registration": "G-YMMD"},
            "flightroute": {
              "airline": {"name": "British Airways", "icao": "BAW", "iata": "BA"},
              "origin": {"iata_code": "JFK", "name": "John F Kennedy"},
              "destination": {"iata_code": "LGW", "name": "London Gatwick"}
            }
          }
        }"#
        .to_owned())
    }
}

#[test]
fn live_snapshot_enriches_adsb_fi_aircraft_into_sky_payload() {
    let source = FixtureSource {
        fi_calls: Cell::new(0),
    };
    let payload = build_live_snapshot(&source, 51.0056, -0.1053, 10.0);
    assert!(payload.feed_ok);
    assert_eq!(source.fi_calls.get(), 1);
    assert_eq!(
        payload
            .aircraft
            .first()
            .map(|row| row.destination_iata.as_str()),
        Some("LGW")
    );
}

struct FallbackSource;

impl AdsbSource for FallbackSource {
    fn fetch_adsb_fi(&self) -> Result<String, FetchError> {
        Err(FetchError::Transport)
    }

    fn fetch_adsb_lol(&self) -> Result<String, FetchError> {
        Ok(r#"{
          "ac": [
            {"hex":"4007ef","flight":"BAW2278 ","t":"B772","alt_baro":15000,"lat":51.01,"lon":-0.11,"dst":4.2,"seen_pos":0.3}
          ]
        }"#
        .to_owned())
    }

    fn fetch_route(&self, _hex: &str, _callsign: &str) -> Result<String, FetchError> {
        Err(FetchError::Transport)
    }
}

#[test]
fn live_snapshot_falls_back_to_adsb_lol_when_fi_fails() {
    let payload = build_live_snapshot(&FallbackSource, 51.0056, -0.1053, 10.0);
    assert!(payload.feed_ok);
    assert_eq!(
        payload.aircraft.first().map(|row| row.callsign.as_str()),
        Some("BAW2278")
    );
}
