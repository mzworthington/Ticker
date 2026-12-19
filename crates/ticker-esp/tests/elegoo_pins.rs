use matrix_esp::{elegoo_esp32_wroom_pins, gpio_is_safe_esp32_output};

#[test]
fn elegoo_wroom_hub75_pins_avoid_flash_strap_and_uart() {
    let pins = elegoo_esp32_wroom_pins();
    let gpios = [
        pins.r1,
        pins.g1,
        pins.b1,
        pins.r2,
        pins.g2,
        pins.b2,
        pins.addr0,
        pins.addr1,
        pins.addr2,
        pins.addr3,
        pins.addr4,
        pins.clock,
        pins.latch,
        pins.blank,
        pins.button,
    ];

    for (index, gpio) in gpios.iter().copied().enumerate() {
        assert!(
            gpio_is_safe_esp32_output(gpio),
            "gpio {gpio} is not a safe output on ESP32-WROOM-32"
        );
        for other in gpios.iter().copied().skip(index + 1) {
            assert_ne!(gpio, other, "gpio {gpio} is assigned twice");
        }
    }

    assert_eq!(
        gpios,
        [25, 26, 27, 14, 13, 21, 23, 22, 19, 18, 32, 5, 17, 16, 4]
    );
    assert!(!gpio_is_safe_esp32_output(0), "GPIO0 is the BOOT strap");
    assert!(!gpio_is_safe_esp32_output(6), "GPIO6 is SPI flash");
    assert!(!gpio_is_safe_esp32_output(12), "GPIO12 is a voltage strap");
    assert!(!gpio_is_safe_esp32_output(34), "GPIO34 is input-only");
}
