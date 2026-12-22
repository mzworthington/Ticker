#![no_std]

use core::fmt::Write;
use heapless::String;
use serde::{Deserialize, Serialize};

pub const TOKEN_MAX_LEN: usize = 24;

pub const LONDON_DIRECTION_WIRE: &[&str] =
    &["inbound", "outbound", "overflight", "internal", "unknown"];

pub const LONDON_AIRPORTS: &[&str] = &["LHR", "LGW", "STN", "LTN", "LCY", "SEN"];

pub const MAX_CYCLE_AIRCRAFT: usize = 3;
pub const CYCLE_DWELL_SECS: u8 = 4;
pub const DEFAULT_NEARBY_RADIUS_NM: f32 = 10.0;
pub const DEFAULT_OVERHEAD_RADIUS_NM: f32 = 3.0;
pub const DEFAULT_HOME_LAT: f64 = 51.0056;
pub const DEFAULT_HOME_LON: f64 = -0.1053;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LondonDirection {
    Inbound,
    Outbound,
    Overflight,
    Internal,
    Unknown,
}

#[must_use]
pub fn london_direction(
    origin_iata: Option<&str>,
    destination_iata: Option<&str>,
) -> LondonDirection {
    let origin_london = origin_iata.is_some_and(is_london_airport);
    let dest_london = destination_iata.is_some_and(is_london_airport);
    match (origin_london, dest_london) {
        (true, true) => LondonDirection::Internal,
        (false, true) => LondonDirection::Inbound,
        (true, false) => LondonDirection::Outbound,
        (false, false) if origin_iata.is_some() && destination_iata.is_some() => {
            LondonDirection::Overflight
        }
        (false, false) => LondonDirection::Unknown,
    }
}

#[must_use]
pub fn is_london_airport(iata: &str) -> bool {
    LONDON_AIRPORTS
        .iter()
        .any(|code| code.eq_ignore_ascii_case(iata))
}

pub const STALE_SEEN_POS_S: f32 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawSighting<'a> {
    pub hex: &'a str,
    pub on_ground: bool,
    pub seen_pos_s: f32,
    pub distance_nm: f32,
}

#[must_use]
pub fn select_nearby<'a>(
    raw: &'a [RawSighting<'a>],
    radius_nm: f32,
) -> heapless::Vec<RawSighting<'a>, 16> {
    let mut nearby = heapless::Vec::new();
    for sighting in raw {
        if sighting.on_ground || sighting.seen_pos_s > STALE_SEEN_POS_S {
            continue;
        }
        if sighting.distance_nm > radius_nm {
            continue;
        }
        if nearby.push(*sighting).is_err() {
            break;
        }
    }
    nearby.sort_unstable_by(|a, b| {
        a.distance_nm
            .partial_cmp(&b.distance_nm)
            .unwrap_or(core::cmp::Ordering::Equal)
    });
    nearby
}

#[must_use]
pub fn cycle_index(elapsed_secs: u32, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let dwell = u32::from(CYCLE_DWELL_SECS);
    let slot = elapsed_secs.checked_div(dwell).unwrap_or(0);
    usize::try_from(slot).unwrap_or(0) % count
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Token(String<TOKEN_MAX_LEN>);

impl Token {
    #[must_use]
    pub fn from_truncated(input: &str) -> Self {
        let mut buf = String::<TOKEN_MAX_LEN>::new();
        for ch in input.chars().take(TOKEN_MAX_LEN) {
            if buf.push(ch).is_err() {
                break;
            }
        }
        Self(buf)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HomePoint {
    pub lat: f64,
    pub lon: f64,
    pub radius_nm: f32,
}

impl HomePoint {
    #[must_use]
    pub const fn haywards_heath() -> Self {
        Self {
            lat: DEFAULT_HOME_LAT,
            lon: DEFAULT_HOME_LON,
            radius_nm: DEFAULT_NEARBY_RADIUS_NM,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AircraftSighting {
    pub hex: Token,
    pub callsign: Token,
    pub airline_icao: Token,
    pub airline_iata: Token,
    pub airline_name: Token,
    pub type_icao: Token,
    pub destination_iata: Token,
    pub destination_name: Token,
    pub origin_iata: Token,
    pub london: LondonDirection,
    pub distance_nm: f32,
    pub altitude_ft: i32,
    pub logo_id: Token,
}

impl AircraftSighting {
    #[must_use]
    pub fn example_inbound() -> Self {
        Self {
            hex: Token::from_truncated("4007ef"),
            callsign: Token::from_truncated("BAW2278"),
            airline_icao: Token::from_truncated("BAW"),
            airline_iata: Token::from_truncated("BA"),
            airline_name: Token::from_truncated("BRITISH"),
            type_icao: Token::from_truncated("B772"),
            destination_iata: Token::from_truncated("LGW"),
            destination_name: Token::from_truncated("GATWICK"),
            origin_iata: Token::from_truncated("JFK"),
            london: LondonDirection::Inbound,
            distance_nm: 4.2,
            altitude_ft: 15000,
            logo_id: Token::from_truncated("BA"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkyPayload {
    pub feed_ok: bool,
    pub home: HomePoint,
    pub aircraft: heapless::Vec<AircraftSighting, MAX_CYCLE_AIRCRAFT>,
}

impl SkyPayload {
    #[must_use]
    pub const fn empty_sky() -> Self {
        Self {
            feed_ok: true,
            home: HomePoint::haywards_heath(),
            aircraft: heapless::Vec::new(),
        }
    }

    #[must_use]
    pub const fn feed_error() -> Self {
        Self {
            feed_ok: false,
            home: HomePoint::haywards_heath(),
            aircraft: heapless::Vec::new(),
        }
    }

    #[must_use]
    pub fn is_empty_sky(&self) -> bool {
        self.feed_ok && self.aircraft.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayLines {
    pub airline: Token,
    pub aircraft_type: Token,
    pub city: Token,
    pub route: Token,
    pub range: Token,
    pub altitude: Token,
}

#[must_use]
pub fn display_lines(sighting: &AircraftSighting) -> DisplayLines {
    let airline = if sighting.airline_iata.as_str().is_empty() {
        sighting.airline_icao.clone()
    } else {
        sighting.airline_iata.clone()
    };
    let origin = if sighting.origin_iata.as_str().is_empty() {
        "UNK"
    } else {
        sighting.origin_iata.as_str()
    };
    let dest = if sighting.destination_iata.as_str().is_empty() {
        "UNK"
    } else {
        sighting.destination_iata.as_str()
    };
    let mut route = Token::from_truncated("");
    let _ = write!(route.0, "{origin}-{dest}");
    let mut range = Token::from_truncated("");
    if sighting.distance_nm >= 9.95 {
        let _ = write!(range.0, "{:.0}NM", sighting.distance_nm);
    } else {
        let _ = write!(range.0, "{:.1}NM", sighting.distance_nm);
    }
    let mut altitude = Token::from_truncated("");
    let thousands = if sighting.altitude_ft <= 0 {
        0
    } else {
        sighting.altitude_ft.saturating_add(500) / 1000
    };
    let _ = write!(altitude.0, "{thousands}K");
    DisplayLines {
        airline,
        aircraft_type: short_type(sighting.type_icao.as_str()),
        city: short_city(sighting),
        route,
        range,
        altitude,
    }
}

fn short_type(type_icao: &str) -> Token {
    let mapped = match type_icao {
        "B772" | "B773" | "B77L" | "B77W" => "777",
        "B788" | "B789" | "B78X" => "787",
        "A388" => "380",
        other => other,
    };
    if mapped.len() == 4 {
        let mut chars = mapped.chars();
        if chars.next().is_some_and(|ch| ch.is_ascii_alphabetic()) {
            return Token::from_truncated(chars.as_str());
        }
    }
    Token::from_truncated(mapped)
}

fn short_city(sighting: &AircraftSighting) -> Token {
    let mut letters = Token::from_truncated("");
    for ch in sighting.destination_name.as_str().chars() {
        if ch.is_ascii_alphabetic() {
            let upper = ch.to_ascii_uppercase();
            if letters.0.push(upper).is_err() {
                break;
            }
        }
    }
    let raw = letters.as_str();
    let trimmed = raw.strip_prefix("LONDON").unwrap_or(raw);
    let source = if trimmed.is_empty() {
        if sighting.destination_iata.as_str().is_empty() {
            "UNK"
        } else {
            sighting.destination_iata.as_str()
        }
    } else {
        trimmed
    };
    let mut city = Token::from_truncated("");
    for ch in source.chars().take(10) {
        if city.0.push(ch).is_err() {
            break;
        }
    }
    city
}

#[must_use]
pub const fn london_label(direction: LondonDirection) -> &'static str {
    match direction {
        LondonDirection::Inbound => "IN LON",
        LondonDirection::Outbound => "OUT LON",
        LondonDirection::Overflight => "OVER",
        LondonDirection::Internal => "LON-LON",
        LondonDirection::Unknown => "UNK",
    }
}
