use serde::Deserialize;

pub const ADSBDB_BASE_URL: &str = "https://api.adsbdb.com/v0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdsbdbRoute {
    pub airline_name: String,
    pub airline_icao: String,
    pub airline_iata: String,
    pub origin_iata: String,
    pub origin_name: String,
    pub destination_iata: String,
    pub destination_name: String,
    pub type_icao: String,
    pub registration: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdsbdbError {
    InvalidJson,
    MissingRoute,
}

#[derive(Debug, Deserialize)]
struct AdsbdbEnvelope {
    response: Option<AdsbdbResponse>,
}

#[derive(Debug, Deserialize)]
struct AdsbdbResponse {
    aircraft: Option<AdsbdbAircraft>,
    flightroute: Option<AdsbdbFlightRoute>,
}

#[derive(Debug, Deserialize)]
struct AdsbdbAircraft {
    icao_type: Option<String>,
    registration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AdsbdbFlightRoute {
    airline: Option<AdsbdbAirline>,
    origin: Option<AdsbdbAirport>,
    destination: Option<AdsbdbAirport>,
}

#[derive(Debug, Deserialize)]
struct AdsbdbAirline {
    name: Option<String>,
    icao: Option<String>,
    iata: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AdsbdbAirport {
    iata_code: Option<String>,
    name: Option<String>,
}

#[must_use]
pub fn adsbdb_lookup_url(hex: &str, callsign: &str) -> String {
    format!("{ADSBDB_BASE_URL}/aircraft/{hex}?callsign={callsign}")
}

pub fn parse_adsbdb_route(body: &str) -> Result<AdsbdbRoute, AdsbdbError> {
    let parsed: AdsbdbEnvelope =
        serde_json::from_str(body).map_err(|_| AdsbdbError::InvalidJson)?;
    let response = parsed.response.ok_or(AdsbdbError::MissingRoute)?;
    let route = response.flightroute.ok_or(AdsbdbError::MissingRoute)?;
    let airline = route.airline.unwrap_or(AdsbdbAirline {
        name: None,
        icao: None,
        iata: None,
    });
    let origin = route.origin.unwrap_or(AdsbdbAirport {
        iata_code: None,
        name: None,
    });
    let destination = route.destination.unwrap_or(AdsbdbAirport {
        iata_code: None,
        name: None,
    });
    let aircraft = response.aircraft.unwrap_or(AdsbdbAircraft {
        icao_type: None,
        registration: None,
    });
    Ok(AdsbdbRoute {
        airline_name: airline.name.unwrap_or_default(),
        airline_icao: airline.icao.unwrap_or_default(),
        airline_iata: airline.iata.unwrap_or_default(),
        origin_iata: origin.iata_code.unwrap_or_default(),
        origin_name: origin.name.unwrap_or_default(),
        destination_iata: destination.iata_code.unwrap_or_default(),
        destination_name: destination.name.unwrap_or_default(),
        type_icao: aircraft.icao_type.unwrap_or_default(),
        registration: aircraft.registration.unwrap_or_default(),
    })
}
