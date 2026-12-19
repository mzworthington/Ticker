use std::collections::HashMap;
use std::hash::BuildHasher;

use sky_protocol::{
    london_direction, select_nearby, AircraftSighting, HomePoint, RawSighting, SkyPayload, Token,
    MAX_CYCLE_AIRCRAFT,
};

use crate::{AdsbAircraft, AdsbdbRoute};

pub const ENRICH_NEAREST: usize = 5;

#[must_use]
pub fn aggregate_sky_payload<S: BuildHasher>(
    aircraft: &[AdsbAircraft],
    routes: &HashMap<String, AdsbdbRoute, S>,
    lat: f64,
    lon: f64,
    radius_nm: f32,
) -> SkyPayload {
    let raw: Vec<RawSighting<'_>> = aircraft
        .iter()
        .map(|row| RawSighting {
            hex: row.hex.as_str(),
            on_ground: row.on_ground,
            seen_pos_s: row.seen_pos_s,
            distance_nm: row.distance_nm,
        })
        .collect();
    let nearby = select_nearby(&raw, radius_nm);
    let mut payload = SkyPayload {
        feed_ok: true,
        home: HomePoint {
            lat,
            lon,
            radius_nm,
        },
        aircraft: heapless::Vec::new(),
    };
    for sighting in nearby.iter().take(MAX_CYCLE_AIRCRAFT) {
        let Some(row) = aircraft
            .iter()
            .find(|candidate| candidate.hex == sighting.hex)
        else {
            continue;
        };
        let _ = payload.aircraft.push(enrich_sighting(row, routes));
    }
    payload
}

fn enrich_sighting<S: BuildHasher>(
    row: &AdsbAircraft,
    routes: &HashMap<String, AdsbdbRoute, S>,
) -> AircraftSighting {
    let route = routes.get(&row.callsign);
    let airline_icao = route
        .map(|value| value.airline_icao.as_str())
        .filter(|value| !value.is_empty())
        .map_or_else(|| callsign_prefix(&row.callsign), ToOwned::to_owned);
    let airline_iata = route
        .map(|value| value.airline_iata.clone())
        .unwrap_or_default();
    let origin = route.map(|value| value.origin_iata.as_str());
    let destination = route.map(|value| value.destination_iata.as_str());
    let type_icao = if row.type_icao.is_empty() {
        route.map_or("", |value| value.type_icao.as_str())
    } else {
        row.type_icao.as_str()
    };
    let logo_id = if airline_iata.is_empty() {
        airline_icao.as_str()
    } else {
        airline_iata.as_str()
    };
    AircraftSighting {
        hex: Token::from_truncated(&row.hex),
        callsign: Token::from_truncated(&row.callsign),
        airline_icao: Token::from_truncated(&airline_icao),
        airline_iata: Token::from_truncated(&airline_iata),
        airline_name: Token::from_truncated(route.map_or("", |value| value.airline_name.as_str())),
        type_icao: Token::from_truncated(type_icao),
        destination_iata: Token::from_truncated(destination.unwrap_or("UNK")),
        destination_name: Token::from_truncated(
            route.map_or("", |value| value.destination_name.as_str()),
        ),
        origin_iata: Token::from_truncated(origin.unwrap_or("")),
        london: london_direction(origin, destination),
        distance_nm: row.distance_nm,
        altitude_ft: row.altitude_ft,
        logo_id: Token::from_truncated(logo_id),
    }
}

fn callsign_prefix(callsign: &str) -> String {
    callsign
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .take(3)
        .collect()
}
