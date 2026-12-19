#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherIcon {
    Sun,
    Cloud,
    Rain,
    Frost,
    Storm,
    Fog,
}

#[must_use]
pub fn detect_weather_icon(summary: &str) -> Option<WeatherIcon> {
    if summary.contains("RAIN") {
        Some(WeatherIcon::Rain)
    } else if summary.contains("FROST") {
        Some(WeatherIcon::Frost)
    } else if summary.contains("STORM") {
        Some(WeatherIcon::Storm)
    } else if summary.contains("FOG") {
        Some(WeatherIcon::Fog)
    } else if summary.contains("CLOUD") {
        Some(WeatherIcon::Cloud)
    } else if summary.contains("SUN") {
        Some(WeatherIcon::Sun)
    } else {
        None
    }
}

#[must_use]
pub fn weather_label_for_icon(summary: &str) -> &str {
    for prefix in ["RAIN ", "SUN ", "CLOUD ", "STORM ", "FOG "] {
        if let Some(rest) = summary.strip_prefix(prefix) {
            return rest;
        }
    }
    summary
}

pub const SUN_ICON_8X8: [&[u8; 8]; 8] = [
    b"...y....",
    b".y.y.y..",
    b"..yyy...",
    b"yyyyyyy.",
    b"..yyy...",
    b".y.y.y..",
    b"...y....",
    b"........",
];

pub const CLOUD_ICON_8X8: [&[u8; 8]; 8] = [
    b"........",
    b"..ccc...",
    b".cwwwc..",
    b"cccccc..",
    b"cccccccc",
    b".cccccc.",
    b"........",
    b"........",
];

pub const RAIN_ICON_8X8: [&[u8; 8]; 8] = [
    b"..cccc..",
    b".cccccc.",
    b"cccccccc",
    b"cccccccc",
    b"........",
    b".b..b..b",
    b"b..b..b.",
    b"........",
];

pub const FROST_ICON_8X8: [&[u8; 8]; 8] = [
    b"...w....",
    b".c.w.c..",
    b"..ccc...",
    b"wwwcwww.",
    b"..ccc...",
    b".c.w.c..",
    b"...w....",
    b"........",
];

pub const STORM_ICON_8X8: [&[u8; 8]; 8] = [
    b"..cccc..",
    b".cccccc.",
    b"cccccccc",
    b"....yy..",
    b"...yy...",
    b"....yy..",
    b"...y....",
    b"........",
];

pub const FOG_ICON_8X8: [&[u8; 8]; 8] = [
    b"........",
    b".cccccc.",
    b"........",
    b"wwwwwww.",
    b"........",
    b".cccccc.",
    b"........",
    b"........",
];
