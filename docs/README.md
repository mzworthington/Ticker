# Ticker docs

This workspace builds household matrix fixtures. **Thameslink Ticker** is the doorway train cue. **Sky Ticker** is the nearby-aircraft glance. Shared hardware notes live here; Sky pages are under [`sky/`](./sky/README.md).

## Thameslink Ticker

Doorway matrix that stays dark when Thameslink and weather are fine, and lights only for real exceptions during the weekday commute.

| Quadrant | Start here |
| --- | --- |
| Tutorial | [Verify the Rust workspace](./tutorials/verify-the-workspace.md) |
| How-to | [Set up a local development environment](./how-to/local-setup.md) · [Wire the 64×32 matrix](./how-to/wire-matrix.md) · [Install on Pico 2 W](./how-to/install-pico.md) · [Wire the ELEGOO ESP32](./how-to/wire-esp32.md) · [Install on the ELEGOO ESP32](./how-to/install-esp.md) · [Run the Worker locally](./how-to/run-worker-locally.md) · [Obtain third-party API credentials](./how-to/obtain-third-party-keys.md) · [Deploy the edge Worker](./how-to/deploy-edge.md) |
| Reference | [Edge API](./reference/edge-api.md) · [Environment variables](./reference/environment.md) |
| Explanation | [System architecture (C4)](./explanation/architecture.md) · [Poll path](./explanation/poll-path.md) · [Dark means good](./explanation/dark-means-good.md) |

## Canonical artefacts

- Wire contract (source of truth): [`openapi/ticker-api.yaml`](./openapi/ticker-api.yaml)
- Product bet and phased plan: [`../PLAN.md`](../PLAN.md)
- Security reporting: [`../SECURITY.md`](../SECURITY.md)

Contract-first rule: change the OpenAPI document first when the payload shape changes. Host tests in `ticker-protocol` reject examples or schema fields the shared Rust types cannot accept.

## Sky Ticker

Nearby planes over the house: [`sky/README.md`](./sky/README.md). Display mockups: [`sky/explanation/display.md`](./sky/explanation/display.md). Architecture: [`sky/explanation/architecture.md`](./sky/explanation/architecture.md). Spec: [`spec/sky-ticker.md`](./spec/sky-ticker.md). Plan: [`../SKY-PLAN.md`](../SKY-PLAN.md). Sky firmware installs: [ESP32](./sky/how-to/install-esp.md) and [Pico 2 W](./sky/how-to/install-pico.md).
