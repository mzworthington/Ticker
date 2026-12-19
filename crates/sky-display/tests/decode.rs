use sky_display::decode_sky_response;

#[test]
fn unauthorized_status_is_rejected() {
    assert!(decode_sky_response(401, b"{}").is_err());
}

#[test]
fn empty_sky_json_decodes() {
    let body =
        br#"{"feed_ok":true,"home":{"lat":51.0056,"lon":-0.1053,"radius_nm":10},"aircraft":[]}"#;
    let payload = decode_sky_response(200, body);
    assert!(payload.is_ok());
    assert!(payload.is_ok_and(|row| row.is_empty_sky()));
}
