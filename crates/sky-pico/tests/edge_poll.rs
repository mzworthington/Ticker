use sky_pico::{poll_edge, EdgeHttpClient, HttpResponse, SkyPollError};

struct ScriptedClient {
    status: u16,
    body: &'static [u8],
    last_authorization: String,
    last_path: String,
}

impl EdgeHttpClient for ScriptedClient {
    fn get<'a>(
        &mut self,
        path: &str,
        authorization: &str,
        buf: &'a mut [u8],
    ) -> Result<HttpResponse<'a>, SkyPollError> {
        self.last_path = path.to_string();
        self.last_authorization = authorization.to_string();
        let len = self.body.len().min(buf.len());
        let Some(dst) = buf.get_mut(..len) else {
            return Err(SkyPollError::Decode);
        };
        let Some(src) = self.body.get(..len) else {
            return Err(SkyPollError::Decode);
        };
        dst.copy_from_slice(src);
        let Some(body) = buf.get(..len) else {
            return Err(SkyPollError::Decode);
        };
        Ok(HttpResponse {
            status: self.status,
            body,
        })
    }
}

#[test]
fn authorized_poll_decodes_empty_sky_payload() {
    let body =
        br#"{"feed_ok":true,"home":{"lat":51.0056,"lon":-0.1053,"radius_nm":10},"aircraft":[]}"#;
    let mut client = ScriptedClient {
        status: 200,
        body,
        last_authorization: String::new(),
        last_path: String::new(),
    };
    let mut buf = [0_u8; 256];

    let payload = poll_edge(&mut client, "sky-key", &mut buf).expect("decode");

    assert_eq!(client.last_authorization, "Bearer sky-key");
    assert_eq!(client.last_path, "/");
    assert!(payload.is_empty_sky());
}

#[test]
fn unauthorized_poll_returns_auth_error_without_decode() {
    let mut client = ScriptedClient {
        status: 401,
        body: br"nope",
        last_authorization: String::new(),
        last_path: String::new(),
    };
    let mut buf = [0_u8; 64];

    let err = poll_edge(&mut client, "bad-key", &mut buf).expect_err("401");
    assert_eq!(err, SkyPollError::Unauthorized);
}
