use sky_display::{decode_sky_response, SkyPollError};
use sky_protocol::SkyPayload;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpResponse<'a> {
    pub status: u16,
    pub body: &'a [u8],
}

pub trait EdgeHttpClient {
    fn get<'a>(
        &mut self,
        path: &str,
        authorization: &str,
        buf: &'a mut [u8],
    ) -> Result<HttpResponse<'a>, SkyPollError>;
}

pub const EDGE_POLL_PATH: &str = "/";

pub fn format_bearer_header(
    api_key: &str,
) -> Result<heapless::String<{ edge_auth::AUTH_CAPACITY }>, SkyPollError> {
    edge_auth::format_bearer_header(api_key).map_err(|_| SkyPollError::Decode)
}

pub fn poll_edge(
    client: &mut impl EdgeHttpClient,
    api_key: &str,
    body_buf: &mut [u8],
) -> Result<SkyPayload, SkyPollError> {
    let authorization = format_bearer_header(api_key)?;
    let response = client.get(EDGE_POLL_PATH, authorization.as_str(), body_buf)?;
    decode_sky_response(response.status, response.body)
}
