use sky_protocol::{london_direction, LondonDirection};

#[test]
fn gatwick_destination_is_london_inbound() {
    assert_eq!(
        london_direction(Some("JFK"), Some("LGW")),
        LondonDirection::Inbound
    );
}

#[test]
fn heathrow_origin_is_london_outbound() {
    assert_eq!(
        london_direction(Some("LHR"), Some("AMS")),
        LondonDirection::Outbound
    );
}
