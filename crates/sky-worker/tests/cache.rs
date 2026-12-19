use sky_worker::{last_good_is_usable, route_cache_is_fresh, snapshot_cache_is_fresh};

#[test]
fn nearby_snapshot_younger_than_ten_seconds_is_fresh() {
    assert!(snapshot_cache_is_fresh(9));
    assert!(!snapshot_cache_is_fresh(11));
}

#[test]
fn route_cache_younger_than_six_hours_is_fresh() {
    assert!(route_cache_is_fresh(6 * 60 * 60 - 1));
    assert!(!route_cache_is_fresh(6 * 60 * 60 + 1));
}

#[test]
fn last_good_snapshot_is_usable_under_sixty_seconds() {
    assert!(last_good_is_usable(59));
    assert!(!last_good_is_usable(61));
}
