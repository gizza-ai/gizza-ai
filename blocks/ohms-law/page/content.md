## Examples

| You know | Voltage | Current | Resistance | Power | Result |
|---|---|---|---|---|---|
| Voltage and resistance | `5 V` | | `330` | | 15.1515 mA, 75.7576 mW |
| Voltage and current | `12 V` | `200 mA` | | | 60 Ω, 2.4 W |
| Voltage and power | `120 V` | | | `60 W` | 500 mA, 240 Ω |
| Current and resistance | | `4 A` | `15` | | 60 V, 240 W |
| Current and power | | `2 A` | | `10 W` | 5 V, 2.5 Ω |
| Resistance and power | | | `1k` | `1/4 W` | 15.8114 V, 15.8114 mA |

Leave the two values you want to calculate empty, or write `solve` in them.

## Formulas

| Given | Voltage V | Current I | Resistance R | Power P |
|---|---|---|---|---|
| V and I | | | V ÷ I | V × I |
| V and R | | V ÷ R | | V² ÷ R |
| V and P | | P ÷ V | V² ÷ P | |
| I and R | I × R | | | I² × R |
| I and P | P ÷ I | | P ÷ I² | |
| R and P | √(P × R) | √(P ÷ R) | | |

All of them follow from V = I × R (Ohm's law) and P = V × I. V is in volts, I in amperes, R in ohms and P in watts. Some countries write U or E for the voltage.

**Worked example:** 9 V across 220 Ω. I = 9 V ÷ 220 Ω = 0.0409 A, or 40.9 mA. P = (9 V)² ÷ 220 Ω = 0.368 W. A 1/4 W resistor would overheat.

## What you can enter

- **Exactly two values.** With three or four, they could contradict each other, so that is refused.
- **Numbers:** a dot is always the decimal point, so `1.500` is 1.5. `1.5e-3` and `5 x 10^3` work, and `1,234.5` is 1234.5. `1,500` is refused, because it could be 1500 or 1.5. `12,5` is read as 12.5, and a note says so. No ranges, percentages, tolerances, calculations, or spaces inside a number.
- **Voltage:** V, mV, µV (or uV) or kV. `3V3` is 3.3 V. `500m` and `500 MV` are refused: write `500 mV`, or `500 megavolt` if you mean that.
- **Current:** A, mA, µA (or uA) or kA. Without a unit it is A, and a note says so from 10 upward, in case you meant mA. `20m` and `20 MA` are refused: write `20 mA`, or `20 megaamp`. mAh is the charge of a battery, not a current.
- **Resistance:** Ω, ohm or R, mΩ, k for kΩ, M for MΩ or G for GΩ. `4k7` is 4.7 kΩ. `10m` is refused, because it could be megohms or milliohms. `10 mΩ` is read as milliohms, with a note. `4E7` is refused too: older markings use E for the decimal point.
- **Power:** W, mW, µW (or uW), kW or MW, and resistor ratings such as `1/4 W`. `5 MW` is read as megawatts, with a note. Horsepower, BTU/h, VA and energy (Wh, J) are refused, and the message says how to convert them.
- **AC:** `230 VAC` and `230 Vrms` are read as RMS values, with a note. Peak and peak-to-peak values are refused, because they give a wrong power.
- **Signs:** a minus sign on voltage and current only gives the direction, and both must have the same sign. Resistance and power are never negative. From resistance and power alone the direction is unknown, so voltage and current are shown as positive, with a note.

## Limits

- Each value is 0, or from 1e-15 to 1e15 in V, A, Ω or W, with at most 100 characters. Results have 6 significant digits.
- An open circuit (a voltage without current) and a short circuit (a voltage over 0 Ω) are refused, because the answer would be infinite. 0 Ω works only together with a current.
- For resistors and loads that act like one, such as heaters. Not for motors, capacitors, inductors or a power factor, and not for LEDs and other semiconductors.
- One resistance only. Combine several resistors into one value first.
- The resistance is taken as constant. In reality it changes with temperature.
- The tool does not check whether a part, wire or fuse can stand the result. Mains voltage can kill: leave that work to someone qualified.

## FAQ

<details>
<summary>How do I convert watts to amps?</summary>

Divide the power by the voltage. Enter both and read the current: 1500 W at 120 V is 12.5 A, at 230 V it is 6.52 A. For motors and electronics on AC, the real current is higher because of the power factor.

</details>

<details>
<summary>What power rating should my resistor have?</summary>

More than the calculated power, and commonly about twice as much so that it stays cooler. For 0.2 W, take a 1/2 W resistor rather than a 1/4 W one.

</details>

<details>
<summary>Can I use this for the resistor of an LED?</summary>

Only for the resistor itself. Subtract the forward voltage of the LED from the supply first. For 5 V and an LED with 2 V, enter 3 V and the wanted current, such as 15 mA: that is 200 Ω.

</details>

<details>
<summary>Why does a light bulb measure far less than the calculated resistance?</summary>

A multimeter measures the cold filament. A 60 W bulb at 120 V has 240 Ω while it glows, but often less than a tenth of that when cold. The calculated value is the one in operation.

</details>

<details>
<summary>Does Ohm's law work for AC?</summary>

Yes, for plain resistances such as heaters, with RMS values. The voltage printed on mains devices, such as 120 V or 230 V, is already RMS. With capacitors, inductors or motors you need the impedance and the power factor, which this tool does not use.

</details>

<details>
<summary>What happens to the power if I double the voltage?</summary>

It becomes four times as large at the same resistance, because the current doubles as well. 5 V across 10 Ω is 2.5 W, 10 V is 10 W.

</details>
