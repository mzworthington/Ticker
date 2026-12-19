# Sky Ticker architecture

Hexagonal Rust: pure `sky-protocol` types, a Cloudflare Worker that fuses ADS-B and route data, and a nearby-aircraft fixture on either a Pico 2 W or an ELEGOO ESP32. The boards do not share a binary. Secrets stay in Bitwarden. The published language at the edge is OpenAPI.

## C4 context

```mermaid
C4Context
  title Sky Ticker - system context
  Person(household, "Household glance", "Looks at the matrix when a plane is audible")
  Person(operator, "Fixture operator", "Deploys Worker, hydrates secrets, mounts hardware")
  System(sky, "Sky Ticker", "Dark-when-empty nearby aircraft glance")
  System_Ext(adsbfi, "adsb.fi", "Live positions around the home point")
  System_Ext(adsblol, "adsb.lol", "Fallback live positions")
  System_Ext(adsbdb, "adsbdb", "Callsign route and airline")
  System_Ext(bws, "Bitwarden Secrets Manager", "Hydrates API keys and Wi-Fi credentials")
  System_Ext(cf, "Cloudflare", "Workers and custom hostname")

  Rel(household, sky, "Sees cycling sightings or dark glass")
  Rel(operator, sky, "Deploys and diagnoses")
  Rel(operator, bws, "Stores and injects secrets")
  Rel(sky, adsbfi, "Reads nearby aircraft", "HTTPS")
  Rel(sky, adsblol, "Falls back when adsb.fi fails", "HTTPS")
  Rel(sky, adsbdb, "Reads route and airline", "HTTPS")
  Rel(sky, cf, "Runs on Workers + DNS")
  Rel(sky, bws, "Consumes hydrated env at build/deploy")
```

## C4 container

```mermaid
C4Container
  title Sky Ticker - containers
  Person(household, "Household glance")
  Container(pico, "sky-pico", "Rust / embassy-rp", "Wi-Fi poller, button diagnostic, HUB75 render")
  Container(esp, "sky-esp", "Rust / esp-hal", "Same glance on the ELEGOO ESP32")
  Container(worker, "sky-worker", "Rust / workers-rs Wasm", "Bearer auth, ADS-B fuse, route cache, /api docs")
  Container(display, "sky-display", "Rust", "Shared paint, logos, JSON decode")
  Container(protocol, "sky-protocol", "Rust #![no_std]", "SkyPayload, ranking, London direction")
  Container(infra, "infra/sky", "Pulumi TypeScript", "Worker script, hostname, secret bindings")
  Container_Ext(adsb, "adsb.fi / adsb.lol")
  Container_Ext(adsbdb, "adsbdb")
  Container_Ext(bws, "Bitwarden SM")

  Rel(household, pico, "Looks at 64×32 matrix")
  Rel(household, esp, "Looks at 64×32 matrix")
  Rel(pico, worker, "GET / with Bearer", "HTTPS JSON")
  Rel(esp, worker, "GET / with Bearer", "HTTPS JSON")
  Rel(pico, display, "Paints SkyPayload")
  Rel(esp, display, "Paints SkyPayload")
  Rel(display, protocol, "Uses shared types")
  Rel(worker, protocol, "Builds SkyPayload")
  Rel(worker, adsb, "Nearby positions", "HTTPS")
  Rel(worker, adsbdb, "Route enrichment", "HTTPS")
  Rel(infra, worker, "Deploys Wasm + bindings")
  Rel(bws, worker, "SKY_TICKER_API_KEY")
  Rel(bws, pico, "SKY_TICKER_API_KEY, WIFI_* at build")
  Rel(bws, esp, "SKY_TICKER_API_KEY, WIFI_* at build")
```

## Related

- Display mockups: [Nearby planes light the glass](./display.md)
- Thameslink containers: [System architecture](../../explanation/architecture.md)
- Pico wiring drawing: [Wire the 64×32 matrix](../../how-to/wire-matrix.md)
