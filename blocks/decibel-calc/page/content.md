## What you can enter

Write the value with its unit, and the unit you want if you have a preference.

| To do | Write |
|---|---|
| Ratio to dB | `ratio 2 power`, `ratio 0.5 voltage`, `10 W / 2 W` |
| dB to ratio | `3 dB power`, `6 dB voltage` |
| Level to value | `30 dBm in W`, `4 dBu in V`, `94 dB SPL in Pa` |
| Value to level | `2 V in dBu`, `5 mW in dBm` |
| dBm to volts | `0 dBm in V at 50 ohm` |
| Combine sources | `80 dB + 85 dB`, `10 x 80 dB`, `90 dB - 85 dB` |
| Gains in a chain | `-10 dBm + 20 dB - 3 dB`, `2 V + 6 dB` |
| Distance, free field | `100 dB SPL at 1 m to 8 m` |

The result shows the formula with your numbers, whether it used the **power** rule (10 × log10) or the **field** rule (20 × log10), and the same value in related units.

## Worked example

What voltage is 0 dBm in a 50 ohm system?

1. dBm is relative to 1 mW, so 0 dBm = 1 mW × 10^(0 / 10) = 0.001 W.
2. V = √(P × R) = √(0.001 W × 50 Ω) = 0.2236 V RMS.
3. In 600 ohm the same 0 dBm is 0.7746 V, which is why 0 dBu is defined as 0.7746 V.

## Common ratios

| dB | Power ratio | Voltage, current or pressure ratio |
|---|---|---|
| -20 | 0.01 | 0.1 |
| -10 | 0.1 | 0.3162 |
| -6 | 0.2512 | 0.5012 |
| -3 | 0.5012 | 0.7079 |
| 0 | 1 | 1 |
| 3 | 1.995 | 1.413 |
| 6 | 3.981 | 1.995 |
| 10 | 10 | 3.162 |
| 20 | 100 | 10 |

## Reference levels

| Unit | 0 dB is | Rule |
|---|---|---|
| dBm | 1 mW | 10 × log10 |
| dBW | 1 W | 10 × log10 |
| dBV | 1 V | 20 × log10 |
| dBu | 0.7746 V (√0.6 V) | 20 × log10 |
| dBmV | 1 mV | 20 × log10 |
| dBµV | 1 µV | 20 × log10 |
| dB SPL | 20 µPa, in air | 20 × log10 |

## Limits

- Decibels from -3000 to 3000, other values from 1e-300 to 1e300, up to 100 terms, 1,000,000,000 equal sources and 2000 characters.
- A ratio, power or voltage of 0 or below has no decibel value.
- Volts are RMS. Peak values (Vp, Vpp) are refused, because the conversion depends on the waveform.
- Impedances run from 0.001 to 1,000,000,000 ohm and are taken as purely resistive.
- Combined levels are for unrelated (incoherent) sources. Two identical signals in phase add up to 6.02 dB instead of 3.01 dB.
- The distance rule is an idealisation: a point source in a free field, without reflections, ground or air absorption.
- Amperes work only for ratios and gains, because there is no standard level for current.
- `1,500` is read as 1500 and `3,5` as 3.5, both with a note. Put `+` or `;` between several levels.
- Upper and lower case matter: `mW` is milliwatt and `MW` megawatt. `mw` and `dBv` are refused as unclear.
- A percentage and a number without a unit are refused. So is plain dB above 20 added to dB SPL, as in `80 dB SPL + 85 dB`, because it could be a second sound or a gain.
- In a link, write `+` as `%2B`, because a plain `+` becomes a space.
- Not included: loudness in phon or sone, A-weighting of a spectrum, and antenna link budgets.

## Questions

<details>
<summary>When is it 10 log and when 20 log?</summary>

Use 10 × log10 for power and intensity, and 20 × log10 for voltage, current and sound pressure. Power grows with the square of these field quantities, and the square turns 10 into 20. If you enter only `ratio 2`, the calculator cannot know which one you mean and gives both: 3.01 dB and 6.02 dB.

</details>

<details>
<summary>Is a voltage gain in dB the same as the power gain?</summary>

Only if both voltages are across the same impedance. An amplifier with a high input impedance and a low output impedance can have 0 dB voltage gain and still a large power gain.

</details>

<details>
<summary>Why is 80 dB + 80 dB not 160 dB?</summary>

Two separate sound sources add their powers, and twice the power is 3.01 dB more, so the total is 83.01 dB. Ten equal sources add 10 dB. This is not the same as sounding twice as loud. Gains are different: an amplifier of 20 dB followed by a cable of -3 dB gives 17 dB, because gains multiply and their decibels add.

</details>

<details>
<summary>Why does dBm to volts need an impedance?</summary>

dBm is a power, and the same power gives a higher voltage across a higher resistance. Usual values are 50 ohm for radio, 75 ohm for video and cable TV, and 600 ohm for older audio lines. The calculator never picks one for you.

</details>

<details>
<summary>What is the difference between dBu and dBV?</summary>

Both measure voltage. dBV is relative to 1 V and dBu to 0.7746 V, so the same voltage is 2.218 dB higher in dBu: 1 V is 0 dBV and 2.218 dBu. In FM broadcasting, dBu often means dBµV/m, a field strength. That is a different unit and not supported.

</details>

<details>
<summary>Can it convert dBFS, dBA or dBi?</summary>

No, these have no fixed value in volts or pascals. dBFS is relative to the full scale of a digital system, so the voltage depends on the converter. dBA is weighted by frequency. dBi is the gain of an antenna compared with an ideal one that radiates equally in all directions. You can still combine the dBA levels of several sources: enter them as plain dB, and the result is in dBA.

</details>
