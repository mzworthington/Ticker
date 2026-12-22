# Install Sky Ticker on the ELEGOO ESP32

Flash `sky-esp` to a **second** ELEGOO ESP32-WROOM-32 so the Thameslink doorway fixture stays live.

`WIFI_SSID`, `WIFI_PASSWORD`, and `SKY_TICKER_API_KEY` are read at compile time.

Reuse the Xtensa toolchain from [Install Thameslink Ticker on the ELEGOO ESP32](../../how-to/install-esp.md).

```bash
source "$HOME/export-esp.sh"
bws run -- cargo run -p sky-esp --config crates/sky-esp/.cargo/config-esp32.toml --release
```

The panel stays dark when the sky is empty, cycles the nearest three aircraft every four seconds, and polls the Worker every five seconds. The bottom-right amber `4s` counts down to the next page and redraws every second. Hold the GPIO4 button for the `ALL CLEAR` / `AUTH/NET` diagnostic flash.

Typecheck without flashing:

```bash
mise run check-esp
```
