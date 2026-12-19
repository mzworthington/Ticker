use sky_worker::match_docs_route;

#[test]
fn docs_route_serves_sky_openapi_yaml() {
    let docs = match_docs_route("/api/openapi.yaml");
    assert!(docs.is_some());
    assert!(docs.is_some_and(|row| row.body.contains("Sky Ticker Edge API")));
}
