## Which resistor is which

```text
Vin ──[ R1 ]──┬── Vout
              │
            [ R2 ]
              │
             GND (0 V)
```

R1 is between the input and the output, R2 between the output and ground. Swapping them gives a different voltage. A load, if any, is parallel to R2. Some drawings and datasheets use other names, so go by the position.

## Examples

| You want | Vin | R1 | R2 | Vout | Load | Result |
|---|---|---|---|---|---|---|
| The output voltage | `5 V` | `10k` | `20k` | | | 3.33333 V |
| R2 | `12 V` | `10k` | | `3.3 V` | | 3.7931 kΩ |
| R1 | `9 V` | | `10k` | `5 V` | | 8 kΩ |
| The input voltage | | `100k` | `33k` | `2.98 V` | | 12.0103 V |
| The output with a load | `5 V` | `1k` | `1k` | | `1k` | 1.66667 V |

Leave the field you want to calculate empty, or write `solve` in it.

## Formulas

- **Vout** = Vin × R2 ÷ (R1 + R2)
- **Vin** = Vout × (R1 + R2) ÷ R2
- **R1** = R2 × (Vin − Vout) ÷ Vout
- **R2** = R1 × Vout ÷ (Vin − Vout)

With a load, use R2 and the load in parallel in place of R2: R2 × load ÷ (R2 + load).

**Worked example:** you want 3.3 V from 12 V, with 10 kΩ for R1. R2 = 10 kΩ × 3.3 V ÷ (12 V − 3.3 V) = 3.793 kΩ. You cannot buy that value. The nearest E24 value, 3.9 kΩ, gives 3.367 V, which is 2.03% too high. The E96 value 3.83 kΩ gives 3.323 V, 0.7% too high.

## What you can enter

- **Numbers:** a dot for decimals, also `1.5e-3` or `5 x 10^3`. `1,500` is refused, because it could be 1500 or 1.5. `12,5` is read as 12.5, and a note says so. No fractions, ranges, percentages, calculations, or spaces inside a number.
- **Voltages:** V, mV, µV (or uV) or kV. Without a unit it is V. `3V3` is 3.3 V. `500m` and `500 MV` are refused: write `500 mV`.
- **Resistances:** Ω, ohm or R, k for kΩ, M for MΩ, G for GΩ. `4k7` is 4.7 kΩ. Without a unit it is Ω, and a note says so below 1000, in case you meant kΩ.
- **A small m for a resistance** is refused, because `10m` could be 10 megohms or 10 milliohms. Write `10M` or `10 milliohm`. `4E7` is refused too: older markings use E for the decimal point.
- **Negative voltages** work if both have the same sign. Both are measured from ground.
- **Load:** a resistance. Leave it empty, or write `none`, if nothing or only a very high resistance is connected. With a load, Vout is the voltage while the load is connected.

## Limits

- Voltages from 1 µV to 1000 kV and resistances from 0.001 Ω to 1000 GΩ, with at most 100 characters per field. A value of 0 is refused.
- Results have 6 significant digits. Currents have no sign.
- Standard values are shown for a calculated resistor from 1 Ω to 10 MΩ.
- Two resistors to ground only: no capacitors or inductors, no divider between two supply voltages, no tolerances. Combine several resistors into one value first.
- A note appears if a resistor gets more than 1/4 W, or if the load lowers the output by more than 10%.
- The tool does not check the voltage rating of a resistor. Mains and other high voltages need suitable parts and insulation.

## FAQ

<details>
<summary>How do I choose R1 and R2 if I know only the voltages?</summary>

The voltages fix only the ratio of the two. Choose R2, such as 10k, and calculate R1. Small values waste power, large ones make the output sensitive to the load. 1 kΩ to 100 kΩ is a common range for signals.

</details>

<details>
<summary>Can I power a device with a voltage divider?</summary>

Usually not. The voltage drops as soon as the device draws current, and changes with that current. Use a voltage regulator. A divider is for signals and measurements, where hardly any current flows out of it.

</details>

<details>
<summary>What do I enter for a load if I know its current?</summary>

Divide the output voltage by the current. A load that draws 10 mA at 3.3 V is 3.3 V ÷ 0.01 A = 330 Ω. Leave R1 or R2 empty and enter 3.3 V as Vout to get the resistor for this load.

</details>

<details>
<summary>Why does my multimeter show less than the calculated voltage?</summary>

The meter is a load as well, often 10 MΩ or 1 MΩ. Enter that as the load. With 10 V and two resistors of 100 kΩ, a 1 MΩ meter shows 4.76 V, not 5 V.

</details>

<details>
<summary>How do I calculate a potentiometer?</summary>

It is a divider in one part. For a 10 kΩ potentiometer at 30%, R2 is 3k (wiper to ground) and R1 is the other 7k.

</details>

<details>
<summary>What is the output resistance for?</summary>

Seen from the output, the divider acts like a voltage source with this resistance in series. A load should have at least 10 times as much, then the voltage falls by at most about 9%. Many analog inputs of microcontrollers also have a highest allowed source resistance in their datasheet.

</details>

<details>
<summary>Does it work for AC?</summary>

Yes, with resistors only and at low frequencies. Enter both voltages as the same kind, RMS, peak or peak-to-peak, without writing VAC or Vpp. The powers are right only with RMS values.

</details>

<details>
<summary>How far off can the output be because of the tolerance?</summary>

Enter the extreme values yourself: R1 at its lowest with R2 at its highest, and the other way round. For 10 kΩ and 10 kΩ with ±5% on 5 V, that is 2.375 V to 2.625 V.

</details>
