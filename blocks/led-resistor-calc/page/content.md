## Examples

| Circuit | Supply | Forward voltage | Current | LEDs | Calculated | Nearest E24 value |
|---|---|---|---|---|---|---|
| Red LED on 5 V | `5 V` | `2 V` | `20 mA` | 1 | 150 Ω | 150 Ω |
| Red LED on a 9 V battery | `9 V` | `2 V` | `20 mA` | 1 | 350 Ω | 360 Ω |
| Three white LEDs on 12 V | `12 V` | `3.2 V` | `20 mA` | 3 | 120 Ω | 120 Ω |
| Indicator in a car | `14.5 V` | `2.1 V` | `10 mA` | 1 | 1.24 kΩ | 1.2 kΩ (next higher: 1.3 kΩ) |

## Formula

**R = (supply − LEDs × forward voltage) ÷ current**

**Worked example:** a red LED with 2 V and 20 mA on 9 V. The resistor gets 9 V − 2 V = 7 V, so R = 7 V ÷ 0.02 A = 350 Ω. The nearest E12 value, 330 Ω, gives 21.2 mA, which is more than you want. The next higher one, 390 Ω, gives 17.9 mA. The resistor turns 7 V × 0.02 A = 0.14 W into heat, so a 1/2 W type has a good margin.

## Nearest or next higher value?

The nearest value (in ohms) can be below the calculated one. The current is then a little above what you entered. The next higher value keeps it at or below that, so it is the safer choice, above all if you entered the highest current the LED may have. The result shows both if they differ.

## Typical forward voltages

The datasheet of your LED has the right value. Without one, these are common estimates:

| Colour | Usual range | Estimate |
|---|---|---|
| Infrared | 1.2 to 1.7 V | 1.2 V |
| Red | 1.8 to 2.1 V | 2 V |
| Orange, yellow | 1.9 to 2.2 V | 2.1 V |
| Green | 2 to 3.1 V | 2.1 V for a simple indicator, 3 V for a very bright one |
| Blue | 3 to 3.7 V | 3.2 V |
| White | 3 to 3.4 V | 3.2 V |

## What you can enter

- **Numbers:** a dot for decimals, also `2e-2` or `2 x 10^-2`. `1,500` is refused, because it could be 1500 or 1.5. `2,1` is read as 2.1, and a note says so. No ranges, tolerances, percentages, fractions, calculations, zero, minus signs, or spaces inside a number.
- **Voltages:** V, mV or kV. Without a unit it is V. `3V3` is 3.3 V. If the supply varies, enter its highest voltage.
- **Forward voltage:** the value of one LED, not the sum. A colour is refused, because it does not give one exact voltage.
- **Current:** mA, A, µA or uA. Without a unit it is mA, and a note says so. Below 1 without a unit is refused, because `0.02` could be amps.
- **LEDs in series:** LEDs in one string with this one resistor. For different types in series, enter the sum of their forward voltages and leave this at 1.

## Limits

- Voltages from 0.1 V to 1000 V, currents from 1 µA to 10 A, 1 to 100 LEDs in series, and at most 100 characters per field.
- DC only. An LED on mains needs a suitable driver, not only a resistor.
- Standard values from 0.1 Ω to 10 MΩ. Results have 6 significant digits.
- The suggested power rating is the smallest common one, from 1/8 W to 10 W, of at least twice the power in the resistor.
- Notes appear if little voltage is left for the resistor, if the resistor gets more than 1 W, or if the supply is above 60 V.
- It does not calculate LEDs in parallel on one resistor, LED driver circuits, or resistor tolerances.

## FAQ

<details>
<summary>What current should I choose?</summary>

At most the continuous forward current in the datasheet, often 20 mA for small LEDs. Modern LEDs are usually bright enough as an indicator at 5 to 10 mA or less. If the LED is driven by a microcontroller pin, also stay below the limit of that pin.

</details>

<details>
<summary>Can several LEDs share one resistor?</summary>

In series, yes: enter how many there are. In parallel, give each LED or string its own resistor. Small differences between LEDs would otherwise make one take more current than the others.

</details>

<details>
<summary>How do I connect 10 white LEDs to 12 V?</summary>

Ten in series would need 32 V. Three in series need 9.6 V, so use three strings of three and one single LED. Calculate a string of 3 (120 Ω at 20 mA) and the single LED (440 Ω) separately. The supply must deliver the current of all strings together, here 80 mA.

</details>

<details>
<summary>Why does the tool warn that little voltage is left for the resistor?</summary>

The forward voltage varies from LED to LED and with temperature. With only 0.3 V for the resistor, an LED that needs 0.1 V less gets a third more current. The note appears if 0.1 V per LED changes the current by more than 20%.

</details>

<details>
<summary>I already have a resistor. What current does it give?</summary>

Current = (supply − LEDs × forward voltage) ÷ resistance. With 5 V, a 2 V LED and 1 kΩ, that is 3 V ÷ 1000 Ω = 3 mA.

</details>

<details>
<summary>Does it matter on which side of the LED the resistor is?</summary>

No. The same current flows through both, so the resistor can be on the plus or the minus side. The LED itself must be the right way round: the longer leg, the anode, usually goes towards plus.

</details>

<details>
<summary>Do 12 V LED strips and "5 V LEDs" need a resistor?</summary>

Usually not. They have resistors or a driver built in and are connected directly to the voltage they are made for.

</details>
