# Sky Ticker edge API

Machine-to-machine JSON for the ESP32 matrix. Canonical contract: [`../openapi/sky-api.yaml`](../openapi/sky-api.yaml).

| Item | Value |
| --- | --- |
| Base URL | `https://sky-ticker.mzworthington.co.uk` |
| Auth | `Authorization: Bearer <SKY_TICKER_API_KEY>` |
| Success | `200` + `Cache-Control: public, max-age=5` |
| Auth failure | `401` before any ADS-B or route lookup |

`london` is `inbound`, `outbound`, `overflight`, `internal`, or `unknown`. Firmware maps `logo_id` to a compiled 12×12 sprite. The panel glance uses type, range, altitude, city, route pair, cycle pips and the amber page countdown; it does not paint the London label.
