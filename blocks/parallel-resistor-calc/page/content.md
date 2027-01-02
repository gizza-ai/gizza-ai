## How to use it

1. Enter the values, such as `4.7k, 10k, 22k`. Put a comma and a space between them, or write one per line.
2. Choose resistors, capacitors or inductors, and parallel or series.
3. Read the total, and how the parts share the current (parallel) or the voltage (series).

**To reach a target:** enter the value that you have, and the total that you want as the target. The result is the one part to add, in parallel or in series. If you enter several values, the part is added to all of them together.

## The rules

| Component | In parallel | In series |
|---|---|---|
| Resistors | 1/R = 1/R1 + 1/R2 + … | R = R1 + R2 + … |
| Capacitors | C = C1 + C2 + … | 1/C = 1/C1 + 1/C2 + … |
| Inductors | 1/L = 1/L1 + 1/L2 + … | L = L1 + L2 + … |

**Worked example:** 100 Ω and 220 Ω in parallel.

- 1/R = 1/100 + 1/220 = 0.0145454…, so R = 68.75 Ω.
- The current splits in the ratio of 1/100 to 1/220: 68.75% goes through the 100 Ω resistor and 31.25% through the 220 Ω resistor.

**Worked example with a target:** you have 100 Ω and need 75 Ω. 1/R = 1/75 − 1/100 = 1/300, so add 300 Ω in parallel.

## What you can enter

| Component | Examples |
|---|---|
| Resistors | `470`, `470R`, `470 Ω`, `470 ohm`, `4.7k`, `4k7`, `4R7`, `2M2`, `1 MΩ`, `10 mΩ` |
| Capacitors | `100n`, `4.7 µF`, `4.7uF`, `4u7`, `220 pF` |
| Inductors | `10 mH`, `4.7 µH`, `4u7`, `100n` |

- **Letters:** `k` and `K` are kilo, `M` is mega and a small `m` is milli. In `4k7` the letter stands at the place of the decimal point, so it is 4.7 kΩ.
- **No unit:** a resistor is read in Ω. Capacitors and inductors need a unit, because `104` on a capacitor is a code for 100 nF.
- **Between values:** a comma, a semicolon or a new line. You can also write `||` for parallel or `+` for series, if that is the connection that you chose. A space alone is refused.
- **Numbers:** use a point for decimals and no thousands separators. `1,500` and `4,7k` are refused. `100,220` is read as two values, with a note.
- **The letter E:** `1e3`, `4E7` and `100E` are refused, because E is an exponent in some countries and means ohm in others.
- **Also refused:** `R47` (write `0.47`), names such as `R1`, tolerances, `3 x 100`, and a list with a full unit at the last value only, such as `10, 22, 47 kΩ`.

## Limits

- 2 to 50 values, or 1 to 49 with a target. At most 2000 characters, and 12 digits and 30 characters per value.
- Resistors: 0, or 1 µΩ to 1000 GΩ. Capacitors: 0.001 pF to 100000 F. Inductors: 0, or 1 pH to 1000000 H.
- All values have the same connection. For a mixed circuit, calculate one group first and enter its total as a value.
- The parts are ideal: no tolerances, no magnetic coupling between inductors, and no leakage in capacitors.
- Not included: impedance at a frequency, power, and the nearest standard value.
- Totals are calculated with exact fractions and shown with 6 digits. "About" means that the value is rounded.

## FAQ

<details>
<summary>Why is the total in parallel lower than the smallest resistor?</summary>

Every branch is one more path for the current, so more current flows at the same voltage. That is the same as a lower resistance. Two equal resistors in parallel give half the value, and three give a third.

</details>

<details>
<summary>Why is my target not possible?</summary>

A resistor in parallel can only make the total lower. From 100 Ω you can get to 75 Ω, but not to 120 Ω. For a higher total, choose series. Capacitors are the other way round: in parallel the total goes up, and in series it goes down.

</details>

<details>
<summary>The resistor I need is not for sale. What now?</summary>

Take a standard value close to it, add it to your list of values, and remove the target. The result then shows the total that you really get.

</details>

<details>
<summary>What does 0 Ω in parallel do?</summary>

It is a short circuit. The total is 0 Ω and all current goes through that branch.

</details>

<details>
<summary>How do capacitors in series share the voltage?</summary>

The smallest capacitor gets the largest part. With 10 µF and 22 µF in series, the 10 µF capacitor gets 68.75% of the voltage. This holds for capacitors that start empty. With a constant voltage, leakage changes it over time, so check the voltage rating with a margin.

</details>
