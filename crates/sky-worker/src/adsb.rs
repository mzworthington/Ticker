use serde::Deserialize;

pub const ADSB_FI_BASE_URL: &str = "https://opendata.adsb.fi/api/v3";
pub const ADSB_LOL_BASE_URL: &str = "https://api.adsb.lol/v2";
pub const ADSB_USER_AGENT: &str = "sky-ticker/0.1";

#[derive(Debug, Clone, PartialEq)]
pub struct AdsbAircraft {
    pub hex: String,
    pub callsign: String,
    pub registration: String,
    pub type_icao: String,
    pub altitude_ft: i32,
    pub lat: f64,
    pub lon: f64,
    pub distance_nm: f32,
    pub seen_pos_s: f32,
    pub on_ground: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdsbError {
    InvalidJson,
}

#[derive(Debug, Deserialize)]
struct AdsbResponse {
    #[serde(default)]
    ac: Vec<AdsbRow>,
}

#[derive(Debug, Deserialize)]
struct AdsbRow {
    hex: Option<String>,
    flight: Option<String>,
    r: Option<String>,
    t: Option<String>,
    alt_baro: Option<serde_json::Value>,
    lat: Option<f64>,
    lon: Option<f64>,
    dst: Option<f32>,
    seen_pos: Option<f32>,
}

#[must_use]
pub fn adsb_fi_radius_url(lat: f64, lon: f64, dist_nm: f32) -> String {
    format!("{ADSB_FI_BASE_URL}/lat/{lat:.4}/lon/{lon:.4}/dist/{dist_nm:.0}")
}

#[must_use]
pub fn adsb_lol_radius_url(lat: f64, lon: f64, dist_nm: f32) -> String {
    format!("{ADSB_LOL_BASE_URL}/lat/{lat:.4}/lon/{lon:.4}/dist/{dist_nm:.0}")
}

pub fn parse_adsb_aircraft(body: &str) -> Result<Vec<AdsbAircraft>, AdsbError> {
    let parsed: AdsbResponse = serde_json::from_str(body).map_err(|_| AdsbError::InvalidJson)?;
    let mut aircraft = Vec::new();
    for row in parsed.ac {
        let Some(hex) = row.hex.filter(|value| !value.is_empty()) else {
            continue;
        };
        let (on_ground, altitude_ft) = altitude_from_baro(row.alt_baro.as_ref());
        if on_ground {
            continue;
        }
        aircraft.push(AdsbAircraft {
            hex,
            callsign: row.flight.unwrap_or_default().trim().to_owned(),
            registration: row.r.unwrap_or_default(),
            type_icao: row.t.unwrap_or_default(),
            altitude_ft,
            lat: row.lat.unwrap_or(0.0),
            lon: row.lon.unwrap_or(0.0),
            distance_nm: row.dst.unwrap_or(f32::MAX),
            seen_pos_s: row.seen_pos.unwrap_or(0.0),
            on_ground,
        });
    }
    Ok(aircraft)
}

fn altitude_from_baro(value: Option<&serde_json::Value>) -> (bool, i32) {
    match value {
        Some(serde_json::Value::String(text)) if text == "ground" => (true, 0),
        Some(serde_json::Value::Number(number)) => (
            false,
            number
                .as_i64()
                .and_then(|v| i32::try_from(v).ok())
                .unwrap_or(0),
        ),
        Some(serde_json::Value::String(text)) => (false, text.parse::<i32>().unwrap_or(0)),
        _ => (false, 0),
    }
}
