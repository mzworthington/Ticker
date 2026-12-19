# Sky Ticker docs

Nearby-aircraft glance for a second ELEGOO ESP32 + 64×32 matrix. The panel cycles the nearest planes and goes dark when the sky is empty.

| Quadrant | Start here |
| --- | --- |
| How-to | Reuse [Wire the ELEGOO ESP32](../how-to/wire-esp32.md). [Install Sky Ticker on the ESP32](./how-to/install-esp.md). [Deploy the Sky edge Worker](./how-to/deploy-edge.md). |
| Reference | [Sky edge API](./reference/edge-api.md) · OpenAPI [`openapi/sky-api.yaml`](./openapi/sky-api.yaml) |
| Explanation | Product plan [`../../SKY-PLAN.md`](../../SKY-PLAN.md) · spec [`../spec/sky-ticker.md`](../spec/sky-ticker.md) · [extraction](./explanation/extraction.md) |

## Data sources

- Live positions: [adsb.fi](https://github.com/adsbfi/opendata) (cite adsb.fi; personal non-commercial)
- Fallback: [adsb.lol](https://www.adsb.lol/) (ODbL)
- Route and airline: [adsbdb](https://www.adsbdb.com/)

The ESP32 polls only the Sky Ticker Worker. Home latitude, longitude, and radius stay in Worker config.
