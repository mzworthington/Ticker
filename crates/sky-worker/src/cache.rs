use sky_protocol::SkyPayload;

pub const SNAPSHOT_FRESH_SECS: u64 = 10;
pub const ROUTE_FRESH_SECS: u64 = 6 * 60 * 60;
pub const LAST_GOOD_SECS: u64 = 60;

#[must_use]
pub const fn snapshot_cache_is_fresh(age_secs: u64) -> bool {
    age_secs < SNAPSHOT_FRESH_SECS
}

#[must_use]
pub const fn route_cache_is_fresh(age_secs: u64) -> bool {
    age_secs < ROUTE_FRESH_SECS
}

#[must_use]
pub const fn last_good_is_usable(age_secs: u64) -> bool {
    age_secs < LAST_GOOD_SECS
}

#[must_use]
pub fn payload_after_upstream_failure(last_good: Option<(&SkyPayload, u64)>) -> SkyPayload {
    match last_good {
        Some((payload, age_secs)) if last_good_is_usable(age_secs) => payload.clone(),
        _ => SkyPayload::feed_error(),
    }
}

#[must_use]
pub fn lookup_cached_route(entry: Option<(&str, u64)>) -> Option<String> {
    match entry {
        Some((body, age_secs)) if route_cache_is_fresh(age_secs) => Some(body.to_owned()),
        _ => None,
    }
}
