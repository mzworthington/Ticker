use ticker_worker::authorize_bearer;

#[test]
fn shared_bearer_gate_accepts_the_configured_key() {
    assert!(authorize_bearer(Some("Bearer secret-key"), "secret-key"));
    assert!(!authorize_bearer(Some("Bearer wrong"), "secret-key"));
}
