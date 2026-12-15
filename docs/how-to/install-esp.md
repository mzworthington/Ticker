# Install Thameslink Ticker on the ELEGOO ESP32

Flash `ticker-esp` to an ELEGOO ESP32-WROOM-32 (CP2102, USB-C). This is a different binary from `ticker-pico`.

`WIFI_SSID`, `WIFI_PASSWORD`, and `THAMESLINK_TICKER_API_KEY` are read at compile time, same as the Pico firmware.

## Toolchain

Once per machine:

```bash
cargo install espup espflash
espup install --targets esp32 --toolchain-version 1.100.0.0
source "$HOME/export-esp.sh"
```

That Xtensa release is [v1.100.0.0](https://github.com/esp-rs/rust-build/releases/tag/v1.100.0.0). Host `mise` Rust is 1.100.1, which espup does not publish. Open a new shell with the `source` line before any `ticker-esp` build. The Xtensa linker is not in the host `mise` Rust toolchain.

## Flash

Hold **BOOT**, tap **EN**, then release **BOOT** if `espflash` cannot sync. Most ELEGOO boards reset into the download mode over the CP2102 port on their own.

```bash
source "$HOME/export-esp.sh"
bws run -- cargo run -p ticker-esp --config crates/ticker-esp/.cargo/config-esp32.toml --release
```

Logs continue on the same serial port after reset. `espflash` is the Cargo runner.

Bench builds that stay lit when trains and weather are fine:

```bash
source "$HOME/export-esp.sh"
bws run -- cargo run -p ticker-esp --config crates/ticker-esp/.cargo/config-esp32.toml --release --features always-display
```

Typecheck without flashing:

```bash
mise run check-esp
```

Wiring: [Wire the matrix to the ELEGOO ESP32](./wire-esp32.md).
