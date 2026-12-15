use ticker_esp::{EDGE_URL, USER_AGENT};

#[test]
fn esp_board_polls_the_same_hallway_edge_as_the_pico() {
    assert_eq!(EDGE_URL, "https://thameslink-ticker.mzworthington.co.uk/");
    assert_eq!(USER_AGENT, "thameslink-ticker-esp/0.1");
}
