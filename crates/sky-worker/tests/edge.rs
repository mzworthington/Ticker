use std::cell::Cell;

use sky_protocol::SkyPayload;
use sky_worker::{plan_edge_get, EdgePlan};

#[test]
fn unauthorized_edge_get_never_invokes_upstream() {
    let called = Cell::new(false);
    let plan = plan_edge_get(None, "secret-key", || {
        called.set(true);
        SkyPayload::empty_sky()
    });
    assert_eq!(
        plan,
        EdgePlan::Unauthorized {
            www_authenticate: true
        }
    );
    assert!(!called.get());
}

#[test]
fn authorized_edge_get_caches_for_five_seconds() {
    let plan = plan_edge_get(
        Some("Bearer secret-key"),
        "secret-key",
        SkyPayload::empty_sky,
    );
    assert!(matches!(
        plan,
        EdgePlan::Ok {
            cache_max_age: 5,
            payload
        } if payload.feed_ok
    ));
}
