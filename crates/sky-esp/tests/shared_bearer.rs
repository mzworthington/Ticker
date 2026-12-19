use edge_auth::format_bearer_header;

#[test]
fn sky_firmware_can_format_a_bearer_header_without_ticker_pico() {
    let header = format_bearer_header("sky-key").expect("header fits");
    assert_eq!(header.as_str(), "Bearer sky-key");
}
