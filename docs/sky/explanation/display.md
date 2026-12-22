# Nearby planes light the glass

The matrix stays black when the sky is empty. When airborne aircraft are inside the nearby radius, it cycles the nearest three and paints airline, type, destination city, route pair, range, altitude and a page countdown.

## Display mockups (64×32 HUB75)

![64x32 HUB75 Sky Ticker mockups showing empty sky, inbound, outbound to Manchester, overflight, unknown logo, NO DATA, ALL CLEAR, and AUTH/NET](../../assets/sky-matrix-mockups.svg)

![Sky Ticker 12x12 airline marks for Gatwick operators and other aircraft that fly overhead](../../assets/sky-logo-marks.svg)

## Sighting layout

A sighting fills four rows. The 12×12 airline mark sits one pixel in from the top and left edges and occupies the left of the first two rows. Text uses 5×7 glyphs from `sky-display`.

| Row | Column | Example | Meaning |
| --- | --- | --- | --- |
| Top | Left | 12×12 mark and `BA` | Airline emblem, then the IATA code. ICAO is used when IATA is missing |
| Top | Right | `777` | Short aircraft type, cyan, right-aligned |
| Second | Left | `4.2NM` | Range from the house, white, starting after the logo |
| Second | Right | `15K` | Altitude rounded to thousands of feet, cyan, right-aligned |
| Third | Left | `MANCHESTER` | Destination city, white, up to 10 letters so the row can fill the panel. A `London` prefix is stripped so `London Gatwick` paints as `GATWICK` |
| Bottom | Left | `JFK-LGW` | Origin-destination pair, white. Missing ends paint as `UNK` |
| Bottom | Right | pips and `4s` | Cyan pip for the aircraft on screen, cloud pips for the others, amber seconds until the next page, plus an amber bar on the last pixel row that shrinks as the dwell runs out |

The airline mark starts at `(1,1)`. Airline and range start at `(14,1)` and `(14,9)`. City starts at `(1,16)` and the pair at `(1,24)`. Distances under 10 NM keep one decimal (`4.2NM`); 10 NM and above drop it (`10NM`) so the five-glyph range stays on the 64-pixel panel. If no compiled mark exists for `logo_id`, the id is drawn as white text in the logo cell.

## Page countdown

Each aircraft stays on the glass for four seconds. The bottom-right amber label counts that dwell down: `4s`, then `3s`, `2s` and `1s`. Firmware redraws the panel every second so the number ticks. The amber bar on the last pixel row shrinks with the same remaining seconds.

Pips sit just left of the countdown. One pip is painted for each of the nearest three aircraft. The current page is cyan; the others are cloud. With a single nearby aircraft the panel still shows one cyan pip and the four-second countdown.

The Worker poll stays on a five-second timer. That clock is independent of the page dwell, so the glass shows time to the next page rather than time to the next poll. A fresh payload appears on the next one-second redraw after the poll returns.

## Payload to pixels

```mermaid
flowchart TD
  start([Payload received]) --> feed{feed_ok?}
  feed -->|no| nodata[NO DATA in crimson]
  feed -->|yes| empty{aircraft empty?}
  empty -->|yes| dark[All pixels black]
  empty -->|no| cycle[Nearest three, 4 s each]
  cycle --> logo{logo_id sprite?}
  logo -->|yes| sprite[12x12 airline mark]
  logo -->|no| fallback[Draw logo_id as white text]
  sprite --> lines[Airline, type, range, altitude, city, route pair, pips and seconds]
  fallback --> lines
```

A button press replaces the glance with a 2-second diagnostic: amber `ALL CLEAR` after a good poll, crimson `AUTH/NET` otherwise. ESP32 uses GPIO4; Pico 2 W uses GP15.

## Domain rules (catalog)

| Topic | Rule |
| --- | --- |
| Empty sky | No nearby aircraft; every pixel stays black |
| Cycle | Nearest 3 airborne aircraft, 4 seconds each |
| Page countdown | Amber `4s` to `1s` until the next page; cyan and cloud pips for the cycle; panel redraws every second |
| Nearby | Inside the Worker radius; default 10 NM |
| Ground | On-ground traffic is omitted |
| Inbound | Destination is a London airport; city such as `GATWICK`; pair `JFK-LGW` |
| Outbound | Origin is a London airport; pair such as `LGW-AGP` |
| Overflight | Neither end is London; pair such as `FRA-ORD` |
| London airports | LHR, LGW, STN, LTN, LCY, SEN |
| Logo | Compiled 12×12 mark for a known IATA or ICAO `logo_id`; otherwise the id as text |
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
