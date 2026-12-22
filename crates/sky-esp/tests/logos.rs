use sky_esp::logo_resolves;

const V1_LOGO_IDS: &[&str] = &[
    "BA", "U2", "FR", "VS", "BY", "LS", "W6", "LH", "AF", "KL", "EK", "QR", "AA", "DL", "UA", "LM",
    "TP", "TAP", "EI", "EIN", "DY", "NOZ", "D8", "VY", "VLG", "N0", "Z0", "NBT", "FI", "ICE", "B6",
    "JBU", "LX", "SWR", "EW", "EWG", "BT", "BTI", "GR", "AUR", "TS", "TSC", "WS", "WJA", "DE",
    "CFG", "XC", "CAI", "XQ", "SXS", "PC", "PGT", "TK", "THY", "A3", "AEE", "UX", "AEA", "I2",
    "IBS", "KM", "KMM", "KQ", "KQA", "AT", "RAM", "GF", "GFA", "AI", "AIC", "SQ", "SIA", "CA",
    "CCA", "MU", "CES", "CZ", "CSN", "ET", "ETH", "G9", "ABY", "OU", "CTN", "SK", "SAS", "AY",
    "FIN", "OS", "AUA", "SN", "BEL", "LO", "LOT", "AZ", "ITY", "IB", "IBE", "AC", "ACA", "CX",
    "CPA", "QF", "QFA", "EY", "ETD", "EJU", "EZS", "EZY", "W9", "W4", "WZZ", "TOM", "EXS", "BAW",
    "RYR", "RUK",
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
