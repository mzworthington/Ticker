use sky_worker::match_docs_route;

#[test]
fn docs_route_serves_sky_openapi_yaml() {
    let docs = match_docs_route("/api/openapi.yaml");
    assert!(docs.is_some());
    assert!(docs.is_some_and(|row| row.body.contains("Sky Ticker Edge API")));
}

#[test]
fn docs_route_serves_sky_ticker_favicon() {
    let docs = match_docs_route("/favicon.svg").expect("expected sky favicon svg");
    assert_eq!(docs.content_type, "image/svg+xml; charset=utf-8");
    assert!(docs.body.contains("<svg"));
    assert!(docs.body.contains("sky-ticker"));
    assert!(!docs.body.contains("thameslink-ticker"));
}
