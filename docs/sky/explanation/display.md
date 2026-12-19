# Nearby planes light the glass

The matrix stays black when the sky is empty. When airborne aircraft are inside the nearby radius, it cycles the nearest three and paints airline, type, destination, London direction, and range.

## Display mockups (64×32 HUB75)

![64x32 HUB75 Sky Ticker mockups showing empty sky, inbound, outbound, overflight, unknown logo, NO DATA, ALL CLEAR, and AUTH/NET](../../assets/sky-matrix-mockups.svg)

The panel uses the shared `sky-display` layout: 16×16 logo at the top-left, airline at `(18,1)`, range right-aligned on the airline row, type at `(18,9)`, route at `(1,18)`, amber London label at `(1,25)`. Distances under 10 NM render as `4.2NM`; 10 NM and above drop the decimal (`10NM`) so the five-glyph range stays on the 64-pixel panel. `SKY-PLAN.md` sketches `TO LGW` beside `IN LON` with the range centred below; firmware draws `TO LGW IN` on the route row and the range beside the airline.

## Payload to pixels

```mermaid
flowchart TD
  start([Payload received]) --> feed{feed_ok?}
  feed -->|no| nodata[NO DATA in crimson]
  feed -->|yes| empty{aircraft empty?}
  empty -->|yes| dark[All pixels black]
  empty -->|no| cycle[Nearest three, 4 s each]
  cycle --> logo{logo_id sprite?}
  logo -->|yes| sprite[16x16 block mark]
  logo -->|no| fallback[Draw logo_id as white text]
  sprite --> lines[Airline, type, route, London label, range]
  fallback --> lines
```

A button press replaces the glance with a 2-second diagnostic: amber `ALL CLEAR` after a good poll, crimson `AUTH/NET` otherwise. ESP32 uses GPIO4; Pico 2 W uses GP15.

## Domain rules (catalog)

| Topic | Rule |
| --- | --- |
| Empty sky | No nearby aircraft; every pixel stays black |
| Cycle | Nearest 3 airborne aircraft, 4 seconds each |
| Nearby | Inside the Worker radius; default 10 NM |
| Ground | On-ground traffic is omitted |
| Inbound | Destination is a London airport; route `TO LGW IN`; amber `IN LON` |
| Outbound | Origin is a London airport; amber `OUT LON` |
| Overflight | Neither end is London; amber `OVER` |
| London airports | LHR, LGW, STN, LTN, LCY, SEN |
| Logo | Compiled 16×16 mark for a v1 `logo_id`; otherwise the id as text |
| Feed | `feed_ok` false paints `NO DATA` |
| Diagnostic | Button flash: `ALL CLEAR` or `AUTH/NET` |

Exact strings live in `sky-protocol` tests (`display_strings`, `london_direction`) and `sky-display` (`render_sky_frame`, `logos`), not in this page.

## Related

- Product plan: [`../../../SKY-PLAN.md`](../../../SKY-PLAN.md)
- Spec: [`../../spec/sky-ticker.md`](../../spec/sky-ticker.md)
- Extraction: [Extracting Sky Ticker](./extraction.md)
- Architecture: [Sky Ticker architecture](./architecture.md)
- Install: [Install Sky Ticker on the ESP32](../how-to/install-esp.md) · [Install Sky Ticker on Pico 2 W](../how-to/install-pico.md)
- Pico wiring drawing: [Wire the 64×32 matrix](../../how-to/wire-matrix.md)
