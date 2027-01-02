## What you can enter

| Wire | Read as |
|---|---|
| `12`, `12 AWG`, `#12` | gauge 12 |
| `0`, `1/0` | gauge 0, one size thicker than gauge 1 |
| `0000`, `4/0`, `-3` | gauge 4/0, the thickest gauge |
| `2.05 mm`, `0.081 in`, `81 mil` | diameter of the bare, solid wire |
| `2.5 mm²` (or `2.5 mm2`) | metal area |
| `250 kcmil` (or `250 MCM`), `6530 cmil` | metal area, up to 2000 kcmil |
| empty or `find` | look for the smallest wire for the run |

A **larger gauge number is a thinner wire**. Three gauges up halve the area, and six gauges up halve the diameter.

For a **voltage drop**, add the one-way length (`30 m` or `100 ft`, always with the unit), the current and the supply voltage. With the length and current only, you get the drop in volts.

## Worked example

A 120 V single-phase circuit of 15 A runs 100 ft one way through AWG 12 copper at 20 °C.

1. AWG 12 is 2.0525 mm thick and has 5.2107 Ω/km.
2. 100 ft is 0.03048 km, and the current flows there and back: 2 × 15 A × 5.2107 Ω/km × 0.03048 km = 4.765 V.
3. 4.765 V of 120 V is 3.97%. For at most 3%, AWG 10 is the smallest gauge, with 2.50%.

At 75 °C, a common temperature for a fully loaded wire, the same AWG 12 loses 5.79 V, or 4.83%.

## AWG chart

Solid copper at 20 °C. The metric size is the nearest one of IEC 60228, not an equal one.

| Gauge | mm | in | mm² | Ω/km | Ω per 1000 ft | Nearest metric mm² |
|---|---|---|---|---|---|---|
| AWG 4/0 | 11.684 | 0.46 | 107.22 | 0.1608 | 0.049012 | 95 |
| AWG 3/0 | 10.405 | 0.40964 | 85.029 | 0.20277 | 0.061803 | 95 |
| AWG 2/0 | 9.2658 | 0.3648 | 67.431 | 0.25568 | 0.077932 | 70 |
| AWG 1/0 | 8.2515 | 0.32486 | 53.475 | 0.32241 | 0.098271 | 50 |
| AWG 1 | 7.3481 | 0.2893 | 42.408 | 0.40655 | 0.12392 | 35 |
| AWG 2 | 6.5437 | 0.25763 | 33.631 | 0.51265 | 0.15626 | 35 |
| AWG 3 | 5.8273 | 0.22942 | 26.67 | 0.64645 | 0.19704 | 25 |
| AWG 4 | 5.1894 | 0.20431 | 21.151 | 0.81515 | 0.24846 | 25 |
| AWG 6 | 4.1154 | 0.16202 | 13.302 | 1.2961 | 0.39506 | 16 |
| AWG 8 | 3.2636 | 0.12849 | 8.3656 | 2.0609 | 0.62818 | 10 |
| AWG 10 | 2.5882 | 0.1019 | 5.2612 | 3.277 | 0.99884 | 6 |
| AWG 12 | 2.0525 | 0.080808 | 3.3088 | 5.2107 | 1.5882 | 4 |
| AWG 13 | 1.8278 | 0.071962 | 2.624 | 6.5706 | 2.0027 | 2.5 |
| AWG 14 | 1.6277 | 0.064084 | 2.0809 | 8.2853 | 2.5254 | 2.5 |
| AWG 16 | 1.2908 | 0.050821 | 1.3087 | 13.174 | 4.0155 | 1.5 |
| AWG 18 | 1.0237 | 0.040303 | 0.82305 | 20.948 | 6.3849 | 0.75 |
| AWG 20 | 0.81182 | 0.031961 | 0.51762 | 33.308 | 10.152 | 0.5 |
| AWG 22 | 0.6438 | 0.025347 | 0.32553 | 52.962 | 16.143 | - |
| AWG 24 | 0.51056 | 0.020101 | 0.20473 | 84.213 | 25.668 | - |
| AWG 26 | 0.40489 | 0.015941 | 0.12876 | 133.9 | 40.814 | - |
| AWG 28 | 0.32109 | 0.012641 | 0.080976 | 212.92 | 64.897 | - |
| AWG 30 | 0.25464 | 0.010025 | 0.050926 | 338.55 | 103.19 | - |
| AWG 32 | 0.20194 | 0.0079503 | 0.032028 | 538.32 | 164.08 | - |
| AWG 34 | 0.16014 | 0.0063049 | 0.020142 | 855.96 | 260.9 | - |
| AWG 36 | 0.127 | 0.005 | 0.012668 | 1,361 | 414.84 | - |
| AWG 38 | 0.10072 | 0.0039652 | 0.0079668 | 2,164.1 | 659.62 | - |
| AWG 40 | 0.079871 | 0.0031445 | 0.0050104 | 3,441.1 | 1,048.8 | - |

## Formulas

- Diameter in inches = 0.005 × 92^((36 − n) / 39), from ASTM B258. For 2/0, 3/0 and 4/0, n is -1, -2 and -3.
- Resistance per metre = resistivity ÷ area. At 20 °C the resistivity is 1.7241 × 10⁻⁸ Ω·m for annealed copper (100% IACS) and 2.8264 × 10⁻⁸ Ω·m for aluminium (61% IACS).
- Per °C above 20 °C, the resistance grows by 0.393% for copper and 0.403% for aluminium.
- DC and single-phase: drop = 2 × current × resistance per length × one-way length. Two conductors carry the current.
- Three-phase, balanced: drop between two lines = √3 × current × resistance per length × one-way length.

## Limits

- **No safe current.** The tool gives no ampacity, and a small voltage drop is not a safety rating. The safe current depends on insulation, bundling, ambient temperature and the electrical code, such as NEC table 310.16. Ask an electrician.
- Gauges 40 to 4/0, and larger wires by area up to 2000 kcmil (1013.4 mm²). The thinnest diameter is 0.0754 mm.
- Solid, round wire. Stranded wire of the same gauge has the same metal area but a larger overall diameter, and often about 2% more resistance.
- Metric cable may have more resistance than its nominal area suggests: for copper, IEC 60228 allows up to about 16% more.
- Only resistance counts for the drop, with power factor 1. Reactance, skin effect and fuses are left out. On thick AC cables the real drop is usually larger.
- The temperature is that of the metal, from -50 to 200 °C. The allowed drop is 0.01% to 50%. The length is 1 cm to 1000 km, the current 1 µA to 100 kA, and the voltage 1 mV to 1000 kV.
- Results have five digits and come from the formula. Handbook tables can differ in the last digit, because they round the diameter first.
- The nearest gauge is the calculated gauge number, rounded. Above 4/0, and for metric sizes, the nearest is the one with the smallest difference in area.

## FAQ

<details>
<summary>What is AWG 12 in mm²?</summary>

3.31 mm², with a diameter of 2.05 mm. It lies between the metric sizes 2.5 and 4 mm². To replace AWG 12 without losing copper, take 4 mm².

</details>

<details>
<summary>Do I enter the length one way or there and back?</summary>

One way, from the source to the load. For DC and single-phase the tool doubles it, because the current also has to come back. If you enter the total length, the drop comes out twice as large as it is.

</details>

<details>
<summary>How much voltage drop is acceptable?</summary>

A common recommendation is at most 3% for one circuit, and that is the default here. Notes in the US electrical code mention 3% for a branch circuit and 5% together with the feeder. Your device or local rules can ask for less.

</details>

<details>
<summary>Why does my 2.5 mm cable give a different gauge?</summary>

Cable sizes are areas, although people often say "2.5 mm cable". 2.5 mm² is 1.78 mm thick, close to AWG 13. `2.5 mm` is read as the diameter, which is close to AWG 10. Write `2.5 mm²` for the cable.

</details>

<details>
<summary>Can I measure the outside of a cable?</summary>

No. Measure one bare, solid wire without insulation. A stranded wire has gaps, so its overall diameter would give a gauge that is too thick. Use the area printed on the cable instead.

</details>

<details>
<summary>Is AWG the same as SWG?</summary>

No. The British Standard Wire Gauge has other diameters for the same numbers. For SWG, enter the diameter in mm.

</details>

<details>
<summary>Which voltage do I enter for three-phase?</summary>

The voltage between two lines, such as 208, 400 or 480 V. If you know the voltage between a line and neutral, multiply it by 1.732. 230 V becomes 398 V.

</details>
