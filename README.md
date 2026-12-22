# <img src="./docs/assets/ticker-logo.svg" alt="" width="36" height="36" valign="middle" /> Ticker

[![CI](https://img.shields.io/github/actions/workflow/status/mzworthington/ticker/ci.yml?branch=main&style=for-the-badge&logo=github-actions&label=CI)](https://github.com/mzworthington/ticker/actions/workflows/ci.yml)
[![CodeQL](https://img.shields.io/github/actions/workflow/status/mzworthington/ticker/codeql.yml?branch=main&style=for-the-badge&logo=github&label=CodeQL)](https://github.com/mzworthington/ticker/actions/workflows/codeql.yml)

Two household 64×32 LED matrices live in this workspace. Each one stays dark until it has something worth a glance. A Pico 2 W or an ELEGOO ESP32 drives the panel. A Rust Cloudflare Worker holds the live data.

## <img src="./docs/assets/logo.svg" alt="" width="28" height="28" valign="middle" /> Thameslink Ticker

The doorway panel for the Haywards Heath to London Bridge commute. On weekday mornings it stays black when Thameslink is fine and the weather is ordinary. It lights for a delay, a cancellation, rain or frost.

![Thameslink Ticker mockups: quiet dark glass, weather only, minor delay and disrupted with frost](./docs/assets/matrix-mockups.svg)

- Quiet: every pixel stays off
- Weather only: rain or frost cue, no train exception
- Minor delay: 1 px amber border, delay lines, next healthy Thameslink
- Disrupted: 2 px crimson border for a cancellation or a delay of 15 minutes or more

The Worker reads Rail Data Marketplace departures and Open-Meteo. The fixture polls `https://thameslink-ticker.mzworthington.co.uk`. Display rules: [Dark means good](./docs/explanation/dark-means-good.md).

## <img src="./docs/assets/sky-logo.svg" alt="" width="28" height="28" valign="middle" /> Sky Ticker

The nearby-aircraft glance. When the sky over the house is empty the panel stays black. When airborne aircraft are inside the nearby radius it cycles the nearest three, four seconds each, and counts those seconds down on the glass.

![Sky Ticker mockups: empty sky, inbound, outbound to Manchester, overflight, unknown logo, NO DATA, ALL CLEAR and AUTH/NET](./docs/assets/sky-matrix-mockups.svg)

A sighting uses four bands on the 64×32 glass:

| Row | Left | Right |
| --- | --- | --- |
| Top | 12×12 airline mark, then the airline code (`BA`) | Short aircraft type (`777`) |
| Second | Range from the house (`4.2NM`) | Altitude in thousands of feet (`15K`) |
| Third | Destination city (`MANCHESTER`) | - |
| Bottom | Origin-destination pair (`JFK-LGW`) | Cycle pips, amber seconds to the next page (`4s`) and an amber dwell bar |

- Empty sky: dark glass
- Feed down: crimson `NO DATA`
- Button: amber `ALL CLEAR` after a good poll, crimson `AUTH/NET` otherwise

Default home is Haywards Heath. Nearby radius is 10 NM. London airports are LHR, LGW, STN, LTN, LCY and SEN. The Worker fuses adsb.fi, adsb.lol fallback and adsbdb routes. The fixture polls `https://sky-ticker.mzworthington.co.uk`. Display rules: [Nearby planes light the glass](./docs/sky/explanation/display.md).

## Hardware

Both products use the same 64×32 HUB75 wiring. Keep Thameslink and Sky on separate boards so the doorway fixture stays live. Pico pin map: [Wire the 64×32 matrix](./docs/how-to/wire-matrix.md). ESP32 pin map: [Wire the ELEGOO ESP32](./docs/how-to/wire-esp32.md).

## Docs

Start at [`docs/README.md`](./docs/README.md):

- Tutorial: verify fmt, Clippy and tests
- How-to: [local setup](./docs/how-to/local-setup.md), hydrate secrets with `bws`, flash Pico or ESP32, deploy either Worker
- Reference: edge APIs and environment names
- Explanation: C4 architecture, poll sequence, display mockups

Thameslink wire contract: [`docs/openapi/ticker-api.yaml`](./docs/openapi/ticker-api.yaml). Sky wire contract: [`docs/sky/openapi/sky-api.yaml`](./docs/sky/openapi/sky-api.yaml). Product bets: [`PLAN.md`](./PLAN.md) and [`SKY-PLAN.md`](./SKY-PLAN.md).

## Workspace

| Crate | Role |
| --- | --- |
| `matrix-display` | Shared 64×32 framebuffer, palette, and 5×7 glyphs |
| `matrix-esp` | ELEGOO ESP32 HUB75 pins and `paint_frame` |
| `edge-auth` | Shared Bearer compare and Authorization header formatting |
| `ticker-protocol` | `#![no_std]` Thameslink payload types and pure evaluators |
| `ticker-worker` | Thameslink Cloudflare Worker (Wasm) edge aggregator |
| `ticker-pico` | Pico 2 W firmware (embassy) |
| `ticker-esp` | ELEGOO ESP32-WROOM-32 Thameslink firmware (esp-hal) |
| `sky-protocol` | `#![no_std]` Sky Ticker payload, ranking, London direction |
| `sky-display` | Shared Sky paint, airline logos, and edge JSON decode |
| `sky-worker` | Cloudflare Worker that fuses ADS-B and route data |
| `sky-esp` | Second ELEGOO ESP32 firmware for the nearby-aircraft glance |
| `sky-pico` | Pico 2 W firmware for the nearby-aircraft glance |

Toolchain: `mise install` (see [`docs/how-to/local-setup.md`](./docs/how-to/local-setup.md)).

```bash
mise run verify
```

## License

See [LICENSE](./LICENSE). Contributing: [CONTRIBUTING.md](./CONTRIBUTING.md). Security: [SECURITY.md](./SECURITY.md).
