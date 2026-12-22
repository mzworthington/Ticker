use matrix_display::Rgb8;
use sky_display::{logo_resolves, render_sky_frame};
use sky_protocol::{AircraftSighting, SkyPayload};

const V1_LOGO_IDS: &[&str] = &[
    "BA", "U2", "FR", "VS", "BY", "LS", "W6", "LH", "AF", "KL", "EK", "QR", "AA", "DL", "UA", "LM",
];

#[test]
fn every_v1_logo_id_resolves_to_a_sprite() {
    for logo_id in V1_LOGO_IDS {
        assert!(logo_resolves(logo_id), "{logo_id} should resolve");
    }
}

#[test]
fn unknown_logo_id_does_not_resolve_to_a_sprite() {
    assert!(!logo_resolves("ZZ"));
}

#[test]
fn british_airways_mark_paints_navy_red_and_white() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    let frame = render_sky_frame(&payload, 0);
    let mut navy = false;
    let mut red = false;
    let mut white = false;
    for row in frame.iter().take(12) {
        for pixel in row.iter().take(12) {
            if pixel.r == 20 && pixel.g == 40 && pixel.b == 120 {
                navy = true;
            }
            if pixel.r == 200 && pixel.g == 16 && pixel.b == 46 {
                red = true;
            }
            if *pixel == Rgb8::WHITE {
                white = true;
            }
        }
    }
    assert!(navy);
    assert!(red);
    assert!(white);
}
