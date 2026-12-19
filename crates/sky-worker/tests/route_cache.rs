use sky_worker::lookup_cached_route;

#[test]
fn fresh_route_cache_entry_is_returned() {
    let body = lookup_cached_route(Some(("{\"ok\":true}", 60)));
    assert_eq!(body.as_deref(), Some("{\"ok\":true}"));
}

#[test]
fn stale_route_cache_entry_is_a_miss() {
    assert!(lookup_cached_route(Some(("{\"ok\":true}", 6 * 60 * 60 + 5))).is_none());
}
