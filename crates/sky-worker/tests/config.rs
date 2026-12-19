use sky_worker::home_from_vars;

#[test]
fn missing_home_vars_default_to_haywards_heath() {
    let home = home_from_vars(None, None, None);
    assert!((home.lat - 51.0056).abs() < f64::EPSILON);
    assert!((home.lon - -0.1053).abs() < f64::EPSILON);
    assert!((home.radius_nm - 10.0).abs() < f32::EPSILON);
}

#[test]
fn home_vars_override_defaults() {
    let home = home_from_vars(Some("51.5"), Some("-0.12"), Some("8"));
    assert!((home.lat - 51.5).abs() < f64::EPSILON);
    assert!((home.lon - -0.12).abs() < f64::EPSILON);
    assert!((home.radius_nm - 8.0).abs() < f32::EPSILON);
}
