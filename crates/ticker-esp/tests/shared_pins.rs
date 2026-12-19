use ticker_esp::{elegoo_esp32_wroom_pins, gpio_is_safe_esp32_output};

#[test]
fn shared_elegoo_pins_match_the_live_thameslink_map() {
    let pins = elegoo_esp32_wroom_pins();
    assert_eq!(pins.r1, 25);
    assert_eq!(pins.button, 4);
    assert!(gpio_is_safe_esp32_output(pins.clock));
}
