# Install Sky Ticker on Pico 2 W

Flash `sky-pico` to a Raspberry Pi Pico 2 W (RP2350) that shares the same 64×32 HUB75 wiring as Thameslink Ticker. Keep the Thameslink Pico on its own board so the doorway fixture stays live.

`WIFI_SSID`, `WIFI_PASSWORD`, and `SKY_TICKER_API_KEY` are read at compile time.

> [`crates/sky-pico/src/main.rs`](../../../crates/sky-pico/src/main.rs) currently reads those values via `option_env!`. The prebuilt `sky-pico-*.uf2` asset from the `release-sky-pico` job in [`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml) is built without those secrets, so until runtime provisioning is added, build a local `.uf2` with your credentials.

Reuse the RP2350 target and wiring from [Install Thameslink Ticker on Pico 2 W](../../how-to/install-pico.md) and [Wire the 64×32 HUB75 matrix](../../how-to/wire-matrix.md).

![Pico 2 W to 64x32 HUB75 matrix wiring diagram](../../assets/pico-hub75-wiring.svg)

```bash
mise run install-pico-target
bws run -- cargo build -p sky-pico --release --target thumbv8m.main-none-eabihf
picotool uf2 convert --family rp2350-arm-s target/thumbv8m.main-none-eabihf/release/sky-pico -t elf /tmp/sky-pico.uf2
```

Hold **BOOTSEL**, copy the UF2 onto the `RP2350` volume, or load with picotool. You can also flash from Cargo (`picotool load` in `.cargo/config.toml`):

```bash
bws run -- cargo run -p sky-pico --bin sky-pico --release --target thumbv8m.main-none-eabihf
```

The panel stays dark when the sky is empty, cycles the nearest three aircraft every four seconds, and polls the Worker every five seconds. The bottom-right amber `4s` counts down to the next page and redraws every second. Press the `GP15` button for the `ALL CLEAR` / `AUTH/NET` diagnostic flash.

Typecheck without flashing:

```bash
cargo check -p sky-pico --target thumbv8m.main-none-eabihf
```
