use sky_display::logo_resolves;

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
