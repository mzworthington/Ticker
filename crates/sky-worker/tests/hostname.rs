use sky_worker::sky_hostname;

#[test]
fn sky_worker_hostname_is_the_dedicated_sky_ticker_host() {
    assert_eq!(sky_hostname(), "sky-ticker.mzworthington.co.uk");
}
