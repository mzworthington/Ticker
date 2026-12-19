use std::collections::HashMap;

use sky_protocol::{select_nearby, RawSighting, SkyPayload};

use crate::{
    aggregate_sky_payload, parse_adsb_aircraft, parse_adsbdb_route, AdsbAircraft, AdsbdbRoute,
    ENRICH_NEAREST,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchError {
    Transport,
}

pub trait AdsbSource {
    fn fetch_adsb_fi(&self) -> Result<String, FetchError>;
    fn fetch_adsb_lol(&self) -> Result<String, FetchError>;
    fn fetch_route(&self, hex: &str, callsign: &str) -> Result<String, FetchError>;
}

#[must_use]
pub fn build_live_snapshot(
    source: &impl AdsbSource,
    lat: f64,
    lon: f64,
    radius_nm: f32,
) -> SkyPayload {
    let body = source
        .fetch_adsb_fi()
        .or_else(|FetchError::Transport| source.fetch_adsb_lol());
    let Ok(body) = body else {
        return SkyPayload::feed_error();
    };
    let Ok(aircraft) = parse_adsb_aircraft(&body) else {
        return SkyPayload::feed_error();
    };
    let routes = enrich_nearest(source, &aircraft, radius_nm);
    aggregate_sky_payload(&aircraft, &routes, lat, lon, radius_nm)
}

fn enrich_nearest(
    source: &impl AdsbSource,
    aircraft: &[AdsbAircraft],
    radius_nm: f32,
) -> HashMap<String, AdsbdbRoute> {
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
    let mut routes = HashMap::new();
    for sighting in nearby.iter().take(ENRICH_NEAREST) {
        let Some(row) = aircraft
            .iter()
            .find(|candidate| candidate.hex == sighting.hex)
        else {
            continue;
        };
        if row.callsign.is_empty() {
            continue;
        }
        let Ok(body) = source.fetch_route(&row.hex, &row.callsign) else {
            continue;
        };
        if let Ok(route) = parse_adsbdb_route(&body) {
            routes.insert(row.callsign.clone(), route);
        }
    }
    routes
}
