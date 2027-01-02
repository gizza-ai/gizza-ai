## How to use it

1. Enter the capacitor C.
2. Choose the circuit: an oscillator (astable) or a single pulse (monostable).
3. Enter **either** the resistors, to get the timing, **or** the wanted timing, to get the resistors. Leave the other fields empty. In a link or on the command line, write `solve` or `none` for them.

| You have | You enter | You get |
|---|---|---|
| Oscillator parts | C, R1, R2 | Frequency, duty cycle, period, time high, time low |
| A wanted frequency | C, frequency, duty cycle | R1 and R2, the nearest E12 or E24 values and what those give |
| Pulse parts | C, R1 | Pulse width |
| A wanted pulse | C, pulse width | R1, the nearest E12 or E24 value and what that gives |

With a tolerance for the resistors or the capacitor you also get the lowest and highest result.

## The circuits

**Astable:** R1 goes from the supply to pin 7, R2 from pin 7 to pins 2 and 6, and C from there to ground. C charges through R1 and R2 and discharges through R2.

**Astable with a diode:** the same, with a diode across R2. Its cathode is on the side of C, so C charges through R1 only.

**Monostable:** R1 goes from the supply to pins 6 and 7, and C from there to ground. A low pulse on pin 2 starts one output pulse.

## Formulas

| | Astable | With a diode across R2 | Monostable |
|---|---|---|---|
| Time high | ln 2 × (R1 + R2) × C | ln 2 × R1 × C | ln 3 × R1 × C |
| Time low | ln 2 × R2 × C | ln 2 × R2 × C | until the next trigger |
| Frequency | 1 ÷ (ln 2 × (R1 + 2 × R2) × C) | 1 ÷ (ln 2 × (R1 + R2) × C) | |
| Duty cycle | (R1 + R2) ÷ (R1 + 2 × R2) | R1 ÷ (R1 + R2) | |

ln 2 = 0.693147 and ln 3 = 1.098612. Datasheets round these: 1.44 in the formula for the frequency gives 0.19% less, and 1.1 for the pulse gives 0.13% more. The result shows that value too.

**Worked example:** R1 = 8.2 kΩ, R2 = 68 kΩ and C = 10 nF. R1 + 2 × R2 = 144.2 kΩ, so the period is 0.693147 × 144,200 × 0.00000001 = 0.0009995 s. That is 1.0005 kHz. The duty cycle is 76.2 ÷ 144.2 = 52.8%.

## What you can enter

- **Resistors:** `4.7k`, `4k7`, `4.7 kΩ`, `470 ohm`, `470R` or `1M`. Without a unit it is Ω. A small `m` is refused, because it means milli.
- **Capacitor:** `100n`, `0.1 uF`, `10 µF`, `470p` or `4n7`. A value without a unit is refused, except below 0.0001, which is read as farads (`1e-7`). `mF` and `MFD` are refused, because they can be microfarads or millifarads. The result repeats C in two units, so that a mistake between nF and µF is easy to see.
- **Frequency:** `50 Hz`, `1.5 kHz` or `0.5`. Without a unit it is Hz. A time such as `20 ms` is read as the period.
- **Duty cycle:** `60%` or `60`. `0.6` is refused, because it could be 60% or 0.6%.
- **Pulse width:** `10 ms`, `500 us`, `5 min`. Without a unit it is seconds. `5m` is refused, because it could be milliseconds or minutes.
- **Numbers:** `1,500` is read as 1500 and `4,7` as 4.7. One value per field, without a voltage, a range or a calculation.

## Limits

- R from 1 Ω to 100 MΩ, C from 1 pF to 10,000 µF, a wanted frequency from 0.00001 Hz to 1 MHz, a duty cycle from 0.1% to 99.9%, a pulse from 1 µs to 1,000,000 s, tolerances from 0% to 50%, and at most 100 characters per field.
- A note appears outside the ranges in the Texas Instruments NE555 and LM555 datasheets: R below 1 kΩ; a timing resistance above 3.4 MΩ (at 5 V) or 10 MΩ (at 15 V); C below 1 nF or above 100 µF; above 100 kHz; and pulses below 10 µs.
- The nearest standard value is the nearest in ohms, for each resistor by itself.
- The range for tolerances takes every part at its worst end. The timer adds its own error: typically 1% in monostable and 2.25% in astable mode, according to the LM555 datasheet.
- It calculates the classic bipolar 555. CMOS versions such as the TLC555 use the same formulas, but allow higher frequencies and larger resistors. Their limits are in their own datasheets.
- It does not calculate modulation with the control pin (pin 5), and it does not simulate the circuit.

## FAQ

<details>
<summary>Why can I not get a 50% duty cycle?</summary>

In the standard circuit C charges through R1 and R2, but discharges through R2 only. The time high is therefore always longer than the time low. With a small R1 and a large R2 you get close to 50%. For exactly 50% or less, choose the circuit with a diode across R2.

</details>

<details>
<summary>How accurate is the circuit with the diode?</summary>

Less accurate, because the voltage across the diode slows the charging down. With 0.7 V across the diode, the time high is 45% longer than calculated at a 5 V supply and 11% longer at 15 V. The result shows both times. Use a trimmer for R1 if the duty cycle matters.

</details>

<details>
<summary>Which capacitor should I choose?</summary>

Start with about 1 nF to 1 µF for more than 1 Hz, with the smaller values for the higher frequencies, and 1 µF to 100 µF for slower circuits. If R1 comes out below 1 kΩ, take a smaller capacitor. If the resistors come out above about 1 MΩ, take a larger one.

</details>

<details>
<summary>Why is my real frequency different?</summary>

Mostly because of the capacitor: ±10% is common, and ±20% for electrolytic types. Enter the tolerances to see the range. For a precise frequency, measure the capacitor or use a trimmer for a part of R2.

</details>

<details>
<summary>Why does a datasheet give a different duty cycle?</summary>

Here the duty cycle is the time high divided by the period. The NE555 datasheet also has an "output driver duty cycle", which is the time low divided by the period: R2 ÷ (R1 + 2 × R2).

</details>

<details>
<summary>Why is the first pulse longer?</summary>

When the power comes on, C starts at 0 V. Later it only goes back to a third of the supply voltage. The first time high is therefore ln 3 × (R1 + R2) × C, about 58% longer than the others.

</details>
