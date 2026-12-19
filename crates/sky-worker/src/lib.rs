mod adsb;
mod adsbdb;
mod aggregate;
mod auth;
mod cache;
mod config;
mod docs_route;
mod edge;
mod snapshot;

pub use adsb::{
    adsb_fi_radius_url, adsb_lol_radius_url, parse_adsb_aircraft, AdsbAircraft, AdsbError,
    ADSB_USER_AGENT,
};
pub use adsbdb::{adsbdb_lookup_url, parse_adsbdb_route, AdsbdbError, AdsbdbRoute};
pub use aggregate::{aggregate_sky_payload, ENRICH_NEAREST};
pub use auth::{authorize_bearer, handle_authenticated_poll, AuthOutcome};
pub use cache::{
    last_good_is_usable, lookup_cached_route, payload_after_upstream_failure, route_cache_is_fresh,
    snapshot_cache_is_fresh, LAST_GOOD_SECS, ROUTE_FRESH_SECS, SNAPSHOT_FRESH_SECS,
};
pub use config::{home_from_vars, sky_hostname, SKY_HOSTNAME};
pub use docs_route::{match_docs_route, DocsResponse, OPENAPI_SPEC_YAML};
pub use edge::{plan_edge_get, EdgePlan};
pub use snapshot::{build_live_snapshot, AdsbSource, FetchError};

pub const WORKSPACE_MEMBER: &str = "sky-worker";

#[cfg(target_arch = "wasm32")]
mod worker_fetch;
