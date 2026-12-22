## Examples

- **Bands to value:** `yellow violet red gold` is 47 × 100 = **4.7 kΩ ±5%**, so between 4.465 kΩ and 4.935 kΩ.
- **Value to bands:** `220` gives **red, red, brown, gold**. With a tolerance of ±1% it gives **red, red, black, black, brown**.

## Color table

These are the meanings in IEC 60062:2016.

| Color | Digit | Multiplier | Tolerance | Temperature coefficient |
|---|---|---|---|---|
| Black | 0 | ×1 | | 250 ppm/K |
| Brown | 1 | ×10 | ±1% | 100 ppm/K |
| Red | 2 | ×100 | ±2% | 50 ppm/K |
| Orange | 3 | ×1k | ±0.05% | 15 ppm/K |
| Yellow | 4 | ×10k | ±0.02% | 25 ppm/K |
| Green | 5 | ×100k | ±0.5% | 20 ppm/K |
| Blue | 6 | ×1M | ±0.25% | 10 ppm/K |
| Violet | 7 | ×10M | ±0.1% | 5 ppm/K |
| Grey | 8 | ×100M | ±0.01% | 1 ppm/K |
| White | 9 | ×1G | | |
| Gold | | ×0.1 | ±5% | |
| Silver | | ×0.01 | ±10% | |
| Pink | | ×0.001 | | |
| No band | | | ±20% | |

## What each band means

| Bands | Order |
|---|---|
| 1 (black) | Zero-ohm link |
| 3 | digit, digit, multiplier (always ±20%) |
| 4 | digit, digit, multiplier, tolerance |
| 5 | digit, digit, digit, multiplier, tolerance |
| 6 | digit, digit, digit, multiplier, tolerance, temperature coefficient |

## How to write a resistance

- `4700`, `4.7k`, `4k7`, `0R47`, `1M` and `220 ohms` all work.
- Use a decimal point and no commas, because `4,700` can be read in two ways.
- A small `m` is rejected for the same reason. Write `10M` for megohms, or `0.01` for 10 milliohms. Exponents such as `4e3` are rejected too.
- 3 or 4 bands show at most two digits, from 0.01 Ω to 99 GΩ. 5 or 6 bands show three, from 0.1 Ω to 999 GΩ. For a value with more digits you get the nearest standard values.

## Checking a resistor

To check a resistor through a link or the command line, give both the bands and the value. You get an error if they do not match. On this page the newest entry replaces the other one.

## Limits

- Only resistors with color bands. Printed SMD codes, capacitors and inductors are not supported.
- A band for the failure rate, found on some military resistors, is not supported. Leave it out.
- A list of bands can be at most 200 characters long, and a resistance 30.

## FAQ

<details>
<summary>Which end do I start from?</summary>

Start at the end where the bands sit close together. The tolerance band is usually set apart, and gold or silver is never the first band. If the bands also make sense from the other end, the result shows that value too. When in doubt, measure the resistor.

</details>

<details>
<summary>Why does my grey or yellow tolerance band look wrong?</summary>

Grey is ±0.01% and yellow ±0.02% in the current standard. Some manufacturers still use grey for ±0.05%. Some high-voltage resistors use yellow instead of gold (±5%) and grey instead of silver (±10%), to keep metal particles out of the coating. The datasheet settles it.

</details>

<details>
<summary>What is the sixth band?</summary>

The temperature coefficient. It says how much the resistance can change per degree. For a 10 kΩ resistor with 50 ppm/K that is up to 0.5 Ω per °C.

</details>

<details>
<summary>What does "standard value" mean?</summary>

Resistors are made in fixed steps, the E series of IEC 60063. E24 is common for ±5% and E96 for ±1%. If your reading is in none of the series, check the colors again. Red, brown and orange are easily confused.

</details>

<details>
<summary>What is a resistor with one black band?</summary>

A zero-ohm link. It is a wire bridge in the shape of a resistor, so that machines can place it.

</details>
