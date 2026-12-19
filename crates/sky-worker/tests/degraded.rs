use sky_protocol::SkyPayload;
use sky_worker::payload_after_upstream_failure;

#[test]
fn last_good_snapshot_is_served_when_upstream_fails_within_a_minute() {
    let last_good = SkyPayload::empty_sky();
    let payload = payload_after_upstream_failure(Some((&last_good, 20)));
    assert!(payload.feed_ok);
}

#[test]
fn stale_or_missing_snapshot_returns_feed_error() {
    let last_good = SkyPayload::empty_sky();
    let stale = payload_after_upstream_failure(Some((&last_good, 90)));
    assert!(!stale.feed_ok);
    let missing = payload_after_upstream_failure(None);
    assert!(!missing.feed_ok);
}
