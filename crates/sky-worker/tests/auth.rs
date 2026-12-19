use std::cell::Cell;

use sky_protocol::SkyPayload;
use sky_worker::{authorize_bearer, handle_authenticated_poll, AuthOutcome};

#[test]
fn missing_authorization_is_rejected() {
    assert!(!authorize_bearer(None, "secret-key"));
}

#[test]
fn matching_bearer_is_accepted() {
    assert!(authorize_bearer(Some("Bearer secret-key"), "secret-key"));
}

#[test]
fn unauthorized_poll_never_invokes_upstream() {
    let called = Cell::new(false);
    let outcome = handle_authenticated_poll(None, "secret-key", || {
        called.set(true);
        SkyPayload::empty_sky()
    });
    assert_eq!(outcome, AuthOutcome::Unauthorized);
    assert!(!called.get());
}
