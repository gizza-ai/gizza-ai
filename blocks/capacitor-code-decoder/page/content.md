## What you can enter

| Marking | Meaning |
|---|---|
| `104` | 10 and four zeros, in picofarads: 100,000 pF = 100 nF = 0.1 µF |
| `100` | 10 and no zeros: **10 pF**, not 100 pF |
| `47` | one or two digits are the value itself: 47 pF |
| `229`, `508` | a last digit 9 means × 0.1 and 8 means × 0.01: 2.2 pF and 0.5 pF |
| `4R7` | R is the decimal point: 4.7 pF |
| `4n7`, `n47`, `100n`, `u1` | the letter is the unit and the decimal point: 4.7 nF, 0.47 nF, 100 nF, 0.1 µF |
| `0.1`, `.047` | a number with a decimal point and no unit is in µF |
| `1J63`, `.1K63` | film capacitor: a number in µF, the tolerance and the voltage: 1 µF ±5% 63 V, and 0.1 µF ±10% 63 V |
| `A5` | two-character SMD code: 100 nF. Capital and small letters differ |
| `104K 50V`, `2A104J` | a code with tolerance and voltage |
| `100n 63`, `10µ 35` | a value and, after the space, the voltage without a V: 100 nF 63 V, and 10 µF 35 V. Without the space the digits are decimals |
| `100 nF`, `0.1 uF`, `4700 pF` | a value, to find its code |

For several capacitors, put a semicolon between them: `104; 223J; 4n7`. The limits are 50 capacitors and 2000 characters.

Type only the code. Leave out logos, series names and date codes.

## Worked example

A green film capacitor is marked `2A104J`.

1. `2A` is the rated voltage: 100 V DC.
2. `10` and `4` are the value: 10 × 10,000 pF = 100,000 pF = 100 nF.
3. `J` is the tolerance, ±5%. A good part measures between 95 nF and 105 nF.

## Common codes

| Code | pF | nF | µF |
|---|---|---|---|
| 100 | 10 | 0.01 | 0.00001 |
| 220 | 22 | 0.022 | 0.000022 |
| 101 | 100 | 0.1 | 0.0001 |
| 471 | 470 | 0.47 | 0.00047 |
| 102 | 1,000 | 1 | 0.001 |
| 222 | 2,200 | 2.2 | 0.0022 |
| 472 | 4,700 | 4.7 | 0.0047 |
| 103 | 10,000 | 10 | 0.01 |
| 223 | 22,000 | 22 | 0.022 |
| 473 | 47,000 | 47 | 0.047 |
| 104 | 100,000 | 100 | 0.1 |
| 224 | 220,000 | 220 | 0.22 |
| 474 | 470,000 | 470 | 0.47 |
| 105 | 1,000,000 | 1,000 | 1 |
| 106 | 10,000,000 | 10,000 | 10 |

## Tolerance letters

| Letter | From 10 pF up | Below 10 pF |
|---|---|---|
| B | ±0.1% | ±0.1 pF |
| C | ±0.25% | ±0.25 pF |
| D | ±0.5% | ±0.5 pF |
| F | ±1% | ±1 pF |
| G | ±2% | ±2 pF |
| H, J, K, M, N | ±3%, ±5%, ±10%, ±20%, ±30% | the same |
| Q | -10% to +30% | the same |
| S | -20% to +50% | the same |
| T | -10% to +50% | the same |
| Z | -20% to +80% | the same |
| W | not used | ±0.05 pF |

These are the letters of IEC 60062; W is from Murata. Some makers use ±1% and ±2% for F and G below 10 pF too. The result tells you when makers differ.

## Voltage codes

| Code | Volts DC | Code | Volts DC | Code | Volts DC |
|---|---|---|---|---|---|
| 0D | 2 | 1H | 50 | 2F* | 315 |
| 0E | 2.5 | 1J | 63 | 2V* | 350 |
| 0G | 4 | 1K | 80 | 2G* | 400 |
| 0L* | 5.5 | 2A | 100 | 2W | 450 |
| 0J | 6.3 | 2Q* | 110 | 2H | 500 |
| 1A | 10 | 2B* | 125 | 2L* | 550 |
| 1C | 16 | 2C* | 160 | 2X* | 600 |
| 1D* | 20 | 2Z* | 180 | 2J | 630 |
| 1E | 25 | 2D | 200 | 3A | 1,000 |
| 1V* | 35 | 2P* | 220 | 3B | 1,250 |
| | | 2E | 250 | 3D | 2,000 |
| | | | | 3F | 3,150 |

From Murata's part numbering for ceramic chip capacitors. The codes with * are from Nichicon's numbering for electrolytic capacitors. Other makers can differ: TDK uses 3F for 3,000 V, and Panasonic uses 2A for 250 V AC in some film part numbers. A code such as `2K` that is in neither table is shown as unknown, not guessed. Voltage codes start with 0, 1, 2 or 3, so `9Z104` is refused.

## Limits

- Values from 0.001 pF to 10,000 F with at most 12 digits.
- Printed voltages from 1 V to 100 kV. Printed tolerances below 100% down and up to 250% up.
- Some markings have several readings and are refused with the way to write them: `1000` (add the unit), `047`, `R5`, `10F` and `100F` (farads, or the tolerance F), `10K63` (10 µF or 10 pF), `104N`, or `2A` alone.
- Names such as X7R and C0G are recognized but not explained.
- Color-coded capacitors, polarity marks and date codes are not read.

## FAQ

<details>
<summary>Is the K in 104K a kilo?</summary>

No. Behind the digits, K is the tolerance ±10%. So `104K` is 100 nF, and a good part has between 90 nF and 110 nF. In the same way M is ±20%, not mega.

</details>

<details>
<summary>Why is 100 only 10 pF?</summary>

The last digit is the number of zeros, and here it is 0. So 10 gets no zeros: 10 pF. The code for 100 pF is `101`. Some old parts do print the plain value, and on an electrolytic capacitor `100` is usually 100 µF. The result lists those readings. A capacitance meter settles it.

</details>

<details>
<summary>What does 1J63 or 1K100 mean on a film capacitor?</summary>

The number is in microfarads, the letter is the tolerance and the last number is the voltage. `1J63` is 1 µF, ±5%, 63 V, and `1K100` is 1 µF, ±10%, 100 V. A point in front is easy to miss: `.1K63` is 0.1 µF. With two digits, as in `10K63`, the number could also be picofarads, so the tool asks for the unit.

</details>

<details>
<summary>What is the rated voltage if there is none on the capacitor?</summary>

You cannot tell from the code. The result then says that the voltage is not in the marking. Look up the part number, or choose a new part with a known rating.

</details>

<details>
<summary>My SMD capacitor has no marking. What now?</summary>

That is normal: most ceramic SMD capacitors are not marked. Measure the part out of the circuit, or look in the schematic. If there is a letter and a digit, such as `A5` or `S3`, it is the two-character code of EIA-198. An extra K or V in front can be the logo of KEMET or Vishay, as in `KA8` (100 µF). In this code the digit 8 means eight zeros, not × 0.01.

</details>

<details>
<summary>Does this work for tantalum and electrolytic capacitors?</summary>

Tantalum capacitors often use the same three digits in picofarads, so `107` is 100 µF. There the last digit 8 means eight zeros, which the result lists as another reading. Aluminum electrolytic capacitors usually show plain microfarads. Enter those with the unit, such as `220 µF 25V`.

</details>
