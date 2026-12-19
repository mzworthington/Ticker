# Sky Ticker — Product Bet & Implementation Plan

| Field | Value |
|-------|-------|
| **Project** | `ticker` workspace, product **Sky Ticker** |
| **Repo** | `github.com/mzworthington/thameslink-ticker` (rename to `ticker` when ready) |
| **Endpoint** | `https://sky-ticker.mzworthington.co.uk` |
| **Kind** | Bet (personal calm-tech fixture on the same ESP32 + 64×32 matrix as Thameslink Ticker) |
| **Status** | Implementing |
| **Owner** | Matthew Z Worthington |
| **Stack** | Rust workspace (`sky-protocol`, `sky-worker`, `sky-esp`) sharing matrix/ESP/auth crates with Thameslink Ticker |

This document is the Sky Ticker plan. Thameslink Ticker remains [`PLAN.md`](./PLAN.md). Production code lands via red → green.

## 1. Product bet

### 1.1 Problem

Hearing a plane and wanting to know what it is, who flies it, where it is going, and whether it is inbound or outbound London currently means unlocking a phone and opening a tracker app.

### 1.2 Belief

We believe that a 64×32 matrix that lights only when aircraft are nearby, and then shows airline mark, type, destination, and London direction, will answer that glance without a phone.

### 1.3 Leading indicator

| Field | Value |
|-------|-------|
| **Signal** | Sampled overhead passes that show the correct airline (or ICAO fallback), type, destination, and London direction within one poll of entering range |
| **Baseline** | Unknown — instrument with a 7-day field log |
| **Success** | At least 4 of 5 sampled passes match |
| **Window** | Seven days after the shelf/window mount |

### 1.4 Kill criteria

Stop or redesign if live positions cannot stay fresh enough to match what is audible overhead; if route/airline enrichment is wrong more than twice in the field week; or if ESP32 Wi-Fi/TLS cannot keep the panel cycling without flicker.

### 1.5 Experiment

Authenticated edge JSON, bench ESP32 fixture, one week of observation. Empty sky is the idle state. No feature flag.

### 1.6 Out of scope

Phone/web UI, historical trails, military/emergency modes, Pico firmware for Sky Ticker, local RTL-SDR, commercial redistribution of ADS-B data, PostHog.

## 2. Display

Cycle the nearest **3** airborne aircraft, **4 seconds** each. Go dark when none are in range.

```text
[16x16 logo]  BA
              A320
TO LGW   IN LON
  4.2NM
```

London airports: `LHR`, `LGW`, `STN`, `LTN`, `LCY`, `SEN`. Default home: Haywards Heath (`51.0056, -0.1053`). Nearby radius **10 NM**. Overhead **3 NM**. Home is Worker config.

## 3. Data

- Live positions: **adsb.fi** `GET /api/v3/lat/{lat}/lon/{lon}/dist/{nm}` (primary), **adsb.lol** fallback
- Enrichment: **adsbdb** `GET /v0/aircraft/{hex}?callsign={callsign}`, cache 6 hours, nearest 5
- Device polls the Worker every **5 s**; Worker caches ADS-B for 8–10 s
- Firmware never talks to ADS-B vendors

## 4. Workspace

Shared crates (`matrix-display`, `matrix-esp`, `edge-auth`) hold pixels, ELEGOO pins, and Bearer checks. Sky crates must not import `ticker-protocol`. Thameslink crates must not import `sky-protocol`.

See [`docs/sky/README.md`](./docs/sky/README.md) and [`docs/spec/sky-ticker.md`](./docs/spec/sky-ticker.md).
