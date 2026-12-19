#![no_std]

use heapless::String;
use subtle::ConstantTimeEq;

const BEARER_PREFIX: &str = "Bearer ";
pub const AUTH_CAPACITY: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BearerFormatError {
    Buffer,
}

#[must_use]
pub fn authorize_bearer(authorization_header: Option<&str>, expected_key: &str) -> bool {
    let Some(header) = authorization_header else {
        return false;
    };
    let Some(token) = header.strip_prefix(BEARER_PREFIX) else {
        return false;
    };
    if token.len() != expected_key.len() {
        return false;
    }
    token.as_bytes().ct_eq(expected_key.as_bytes()).into()
}

pub fn format_bearer_header(api_key: &str) -> Result<String<AUTH_CAPACITY>, BearerFormatError> {
    let mut authorization = String::<AUTH_CAPACITY>::new();
    authorization
        .push_str(BEARER_PREFIX)
        .map_err(|()| BearerFormatError::Buffer)?;
    authorization
        .push_str(api_key)
        .map_err(|()| BearerFormatError::Buffer)?;
    Ok(authorization)
}
