use sky_pico::DIAGNOSTIC_FLASH_MS;

#[test]
fn diagnostic_flash_lasts_two_seconds() {
    assert_eq!(DIAGNOSTIC_FLASH_MS, 2_000);
}
