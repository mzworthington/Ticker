<p align="left">
  <img src="./docs/assets/logo.svg" alt="ticker logo" width="64" height="64" />
</p>

# ticker

[![CI](https://img.shields.io/github/actions/workflow/status/mzworthington/ticker/ci.yml?branch=main&style=for-the-badge&logo=github-actions&label=CI)](https://github.com/mzworthington/ticker/actions/workflows/ci.yml)
[![CodeQL](https://img.shields.io/github/actions/workflow/status/mzworthington/ticker/codeql.yml?branch=main&style=for-the-badge&logo=github&label=CodeQL)](https://github.com/mzworthington/ticker/actions/workflows/codeql.yml)

One workspace, two household matrix fixtures. **Thameslink Ticker** stays dark when the Haywards Heath commute is fine. **Sky Ticker** stays dark when the sky over the house is empty.

## Docs

Start at [`docs/README.md`](./docs/README.md):

- Tutorial: verify fmt, Clippy, and tests
- How-to: [local setup](./docs/how-to/local-setup.md), hydrate secrets with `bws`, deploy the edge Worker
- Reference: edge API and environment names
- Explanation: C4 architecture, poll sequence, dark-means-good flow

Thameslink wire contract: [`docs/openapi/ticker-api.yaml`](./docs/openapi/ticker-api.yaml). Product bets: [`PLAN.md`](./PLAN.md) and [`SKY-PLAN.md`](./SKY-PLAN.md). Live edges stay `thameslink-ticker.mzworthington.co.uk` and `sky-ticker.mzworthington.co.uk`.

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
