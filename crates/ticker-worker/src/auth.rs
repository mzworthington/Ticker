use ticker_protocol::TickerPayload;

pub use edge_auth::authorize_bearer;

#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "fixed-capacity heapless TickerPayload avoids heap allocations in shared no_std type"
)]
pub enum AuthOutcome {
    Ok(TickerPayload),
    Unauthorized,
}

#[must_use]
pub fn handle_authenticated_poll<F>(
    authorization_header: Option<&str>,
    expected_key: &str,
    upstream: F,
) -> AuthOutcome
where
    F: FnOnce() -> TickerPayload,
{
    if !authorize_bearer(authorization_header, expected_key) {
        return AuthOutcome::Unauthorized;
    }
    AuthOutcome::Ok(upstream())
}
