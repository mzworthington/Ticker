use sky_protocol::{HomePoint, DEFAULT_HOME_LAT, DEFAULT_HOME_LON, DEFAULT_NEARBY_RADIUS_NM};

pub const SKY_HOSTNAME: &str = "sky-ticker.mzworthington.co.uk";

#[must_use]
pub const fn sky_hostname() -> &'static str {
    SKY_HOSTNAME
}

#[must_use]
pub fn home_from_vars(lat: Option<&str>, lon: Option<&str>, radius_nm: Option<&str>) -> HomePoint {
    HomePoint {
        lat: lat
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_HOME_LAT),
        lon: lon
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_HOME_LON),
        radius_nm: radius_nm
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_NEARBY_RADIUS_NM),
    }
}
