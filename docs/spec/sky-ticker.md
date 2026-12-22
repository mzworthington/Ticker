# Sky Ticker specification

## Bounded context

Sky Ticker owns nearby aircraft sightings for one household home point. It does not own Thameslink departures, weather, or ADS-B vendor schemas. Live positions and route lookups are mapped at the Worker edge into `SkyPayload`.

## Glossary

| Term | Meaning |
| --- | --- |
| Home | Configured latitude and longitude of the house |
| Nearby | Airborne aircraft inside the nearby radius |
| Overhead | Nearby and at most 3 NM from home |
| London inbound | Destination is a London airport |
| London outbound | Origin is a London airport |
| Overflight | Neither origin nor destination is a London airport |
| Empty sky | No nearby aircraft; the matrix stays dark |
| Sighting | One enriched aircraft row on the payload |

London airports: LHR, LGW, STN, LTN, LCY, SEN.

## Acceptance scenarios

```gherkin
Feature: Nearby aircraft glance
  Scenario: Empty sky stays dark
    Given no airborne aircraft are inside the nearby radius
    When the matrix renders the payload
    Then every pixel remains black

  Scenario: Closest planes cycle
    Given three airborne aircraft are nearby
    When the matrix renders the payload
    Then it shows the closest aircraft first
    And it cycles the next two every four seconds
    And the glass counts down the seconds remaining on the current page

  Scenario: Inbound London shows destination city and route pair
    Given a nearby flight whose destination is Gatwick
    When the Worker builds the sighting
    Then london is inbound
    And the matrix shows GATWICK and the origin-destination pair

  Scenario: Outbound London
    Given a nearby flight whose origin is Heathrow
    When the Worker builds the sighting
    Then london is outbound
    And the matrix shows the destination city and origin-destination pair

  Scenario: Overflight
    Given a nearby flight from Dublin to Amsterdam
    When the Worker builds the sighting
    Then london is overflight
    And the matrix shows the destination city and origin-destination pair

  Scenario: Ground traffic is ignored
    Given an aircraft on the ground inside the radius
    When nearby aircraft are selected
    Then that aircraft is omitted

Feature: Auth boundary
  Scenario: Missing bearer never touches upstream
    Given no Authorization header
    When the Worker receives GET /
    Then the response is 401
    And adsb.fi is not called

Feature: Device diagnostic
  Scenario: Button proves path health
    Given the fixture is powered
    When the tactile button is pressed
    Then a 2-second diagnostic flash shows ALL CLEAR or AUTH/NET
```

## Cross-functional criteria

- Security: public hostname, Bearer required, deny before ADS-B.
- Load: Worker cache so 5 s device polls do not multiply vendor calls; stay inside adsb.fi 1 request per second.
- Attribution: docs cite adsb.fi, adsb.lol, and adsbdb.
- Browser E2E: skip (no web UI).

## Bet

Contract for the payload shape; bet for the field-week glance. Leading indicator: 4 of 5 sampled overhead passes match airline, type, destination, and London direction. Flag: n/a.
