use sky_protocol::{select_nearby, RawSighting};

#[test]
fn ground_and_stale_aircraft_are_dropped() {
    let raw = [
        RawSighting {
            hex: "aaa",
            on_ground: true,
            seen_pos_s: 0.2,
            distance_nm: 1.0,
        },
        RawSighting {
            hex: "bbb",
            on_ground: false,
            seen_pos_s: 45.0,
            distance_nm: 2.0,
        },
        RawSighting {
            hex: "ccc",
            on_ground: false,
            seen_pos_s: 0.4,
            distance_nm: 3.5,
        },
    ];
    let nearby = select_nearby(&raw, 10.0);
    assert_eq!(nearby.len(), 1);
    assert_eq!(nearby.first().map(|sighting| sighting.hex), Some("ccc"));
}
