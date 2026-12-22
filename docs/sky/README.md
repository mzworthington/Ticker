# Sky Ticker docs

Nearby-aircraft glance for a 64×32 matrix on either a second ELEGOO ESP32 or a Raspberry Pi Pico 2 W. The panel cycles the nearest planes, counts down the seconds to the next page and goes dark when the sky is empty.

| Quadrant | Start here |
| --- | --- |
| How-to | Reuse [Wire the ELEGOO ESP32](../how-to/wire-esp32.md) or [Wire the 64×32 matrix](../how-to/wire-matrix.md). [Install Sky Ticker on the ESP32](./how-to/install-esp.md). [Install Sky Ticker on Pico 2 W](./how-to/install-pico.md). [Deploy the Sky edge Worker](./how-to/deploy-edge.md). |
| Reference | [Sky edge API](./reference/edge-api.md) · OpenAPI [`openapi/sky-api.yaml`](./openapi/sky-api.yaml) |
| Explanation | [Display mockups](./explanation/display.md) · [Architecture](./explanation/architecture.md) · Product plan [`../../SKY-PLAN.md`](../../SKY-PLAN.md) · spec [`../spec/sky-ticker.md`](../spec/sky-ticker.md) · [extraction](./explanation/extraction.md) |

## Data sources

- Live positions: [adsb.fi](https://github.com/adsbfi/opendata) (cite adsb.fi; personal non-commercial)
- Fallback: [adsb.lol](https://www.adsb.lol/) (ODbL)
- Route and airline: [adsbdb](https://www.adsbdb.com/)

The ESP32 and Pico poll only the Sky Ticker Worker. Home latitude, longitude, and radius stay in Worker config.
