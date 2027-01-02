## What do you want to know?

| You want | Fill in | Example | Result |
|---|---|---|---|
| The runtime | Capacity and load | `2000 mAh`, `50 mA` | 40 h |
| The capacity for a runtime | Load and wanted runtime | `50 mA`, `24 h`, 80% usable | 1,500 mAh |
| mAh to Wh, or Wh to mAh | Capacity and voltage | `10000 mAh`, `3.7 V` | 37 Wh |
| The average of an active and a sleep load | Load, load while asleep, active part | `80 mA`, `10 µA`, `1%` | 0.8099 mA |

Leave the other fields empty, or write `none` in them. On the command line and in links, write `solve` for a capacity that you want to calculate, and `none` for the load of a conversion. With the capacity, the last one gives the runtime of a device that sleeps. The voltage is needed for a capacity in mAh with a load in watts, and for Wh with mA. The calculator asks for it and never assumes one.

## Formulas

- **Runtime in hours** = capacity × usable share × efficiency ÷ load
- **Capacity** = load × hours ÷ usable share ÷ efficiency
- **Wh** = Ah × V, and **mAh** = Wh ÷ V × 1000
- **Average load** = active load × active share + sleep load × (100% − active share)

**Worked example:** a 12 V battery of 100 Ah feeds a 60 W device through an inverter with 85% efficiency, and you want to use only half of the battery. The battery holds 100 Ah × 12 V = 1,200 Wh. 1,200 Wh × 50% × 85% = 510 Wh reach the device. 510 Wh ÷ 60 W = 8.5 hours.

## What you can enter

- **Capacity:** mAh, Ah, mWh, Wh or kWh. Small or capital letters do not matter: `mah` and `MAH` are mAh. Only `MWh` is refused, because it means a million Wh.
- **Load:** µA (or uA), mA, A, µW, mW, W or kW. `MA` is read as mA, and a note says so. `MW` is refused. `5V 2A` is refused too, and the message gives the power, 10 W.
- **Voltage:** in V, or mV. The V can be left out. It is the voltage of the battery, not of the mains or a USB output.
- **Wanted runtime:** such as `24 h`, `90 min`, `8 h 30 min`, `30 days` or `6 months`. A year is counted as 365.25 days. `8:30` and `6 m` are refused, because they have two meanings.
- **Percentages:** `85` and `85%` are the same. For the usable share and the efficiency, `0.85` is read as 85%, with a note, and a bare `1` is refused. For the active part, write small values with the sign, `0.5%`. A bare `1` is 1% there.
- **Numbers:** `10,000` is read as 10000 and `10.000` as 10, each with a note. Write `10000` to be sure. No spaces inside a number, no ranges and no calculations.

Except for the voltage, the percentages and a sleep load of 0, a number without a unit is refused.

## Limits

- This is an estimate. The real runtime is shorter at high currents, in the cold and with an old battery.
- Capacity from 0.001 mAh to 1,000,000 Ah, or 0.001 mWh to 1,000 kWh. Load from 0.001 µA to 1,000,000 A, or 0.001 µW to 1,000 kW. Voltage from 0.1 V to 1,500 V. Usable share and efficiency from 1% to 100%. Wanted runtime from 1 second to 100 years. At most 100 characters per field.
- Results have 6 significant digits. Days and years in brackets have at most 2 decimals.
- Above 10 years, a note reminds you of self-discharge, which is not in the calculation.
- Not included: Peukert's law, self-discharge, charging time, cells in series or parallel, and airline limits.

## FAQ

<details>
<summary>How long does a 10,000 mAh power bank run a 5 V device?</summary>

Its mAh are usually counted at the 3.7 V of the cell inside, not at the 5 V output. It holds 10 Ah × 3.7 V = 37 Wh, which is only 7,400 mAh at 5 V. Enter 10000 mAh, 3.7 V, the load in W (volts × amperes at the output) and an efficiency, such as 85%. A device that draws 5 W then runs for 37 Wh × 85% ÷ 5 W = 6.29 hours.

</details>

<details>
<summary>Do I enter the current of the battery or of the device?</summary>

The current that flows out of the battery. Without a converter, both are the same. With a converter or inverter in between they differ, so enter the power of the device in W and the voltage of the battery.

</details>

<details>
<summary>What should I enter as the usable share?</summary>

The part that you take out before you recharge or the device switches off. Lead-acid batteries are often used to only about 50%, because deep discharge shortens their life. Many lithium batteries allow 80% or more. The datasheet of the battery is the best source.

</details>

<details>
<summary>How do I find the active part of the time?</summary>

Divide the active time by the whole cycle and multiply by 100. A sensor that wakes up every 60 seconds and works for 0.6 seconds is active for 1% of the time.

</details>

<details>
<summary>Can I use the rating of the charger or the label as the load?</summary>

That is the maximum, and most devices draw less on average. The runtime is then too short. Measure the current or the power for a better estimate.

</details>

<details>
<summary>Why does my battery not last as long as calculated?</summary>

The printed capacity is measured at a low current and at room temperature. At high currents, in the cold and after many charges a battery delivers less. Many devices also switch off before it is empty. A lower usable share takes this into account.

</details>
