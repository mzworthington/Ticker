# Wire the 64×32 HUB75 matrix to the ELEGOO ESP32

Connect the same Adafruit 64×32 panel (1/16 scan) to an ELEGOO ESP32-WROOM-32 USB-C board. The Pico 2 W and this board do not share a binary. Move the ribbon to the board you flashed.

GPIO numbers are the ones printed on the ELEGOO silkscreen. They are the map in `elegoo_esp32_wroom_pins`.

## Power

Power the matrix from the 5 V supply. Power the dev board from USB-C. Tie the grounds together. Do not feed the matrix from the board's 5 V pin.

```mermaid
flowchart LR
  PSU["5 V PSU"] --> MAT["Matrix spade +5 V and GND"]
  USB["USB-C"] --> ESP["ELEGOO dev board"]
  PSU -->|"GND"| ESP
```

## HUB75

Leave HUB75 `E` unconnected. `addr4` (GPIO32) is driven for the I2S driver and is not wired to the panel.

| HUB75 | Signal | ESP32 GPIO |
| --- | --- | --- |
| 1 | R1 | 25 |
| 2 | G1 | 26 |
| 3 | B1 | 27 |
| 4 | GND | GND |
| 5 | R2 | 14 |
| 6 | G2 | 13 |
| 7 | B2 | 21 |
| 8 | E | leave open |
| 9 | A | 23 |
| 10 | B | 22 |
| 11 | C | 19 |
| 12 | D | 18 |
| 13 | CLK | 5 |
| 14 | LAT | 17 |
| 15 | OE | 16 |
| 16 | GND | GND |

These jumper wires are 3.3 V logic, the same as the Pico. If the panel stays dark, add a 74HCT245 from the ESP32 pins up to 5 V.

## Diagnostic button

GPIO4 is an input with a pull-up. One leg to GPIO4, the other to GND. A press flashes `ALL CLEAR` or `AUTH/NET` for two seconds.

## Which board is live

Only the board with the ribbon drives the panel. Flash Thameslink with [Install on the ELEGOO ESP32](./install-esp.md) or [Install on Pico 2 W](./install-pico.md). Flash Sky Ticker with [Install Sky Ticker on the ESP32](../sky/how-to/install-esp.md) or [Install Sky Ticker on Pico 2 W](../sky/how-to/install-pico.md).
