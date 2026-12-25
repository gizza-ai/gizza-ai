## Example

You charge a 75 kWh battery from 20% to 80% at home. Electricity costs $0.17 per kWh, the charger gives 7.4 kW and the car goes 3 miles per kWh:

| Result | |
|---|---|
| Cost | $8.50 |
| Added range | 135 miles (217 km) |
| Charging time | 6 h 45 min |
| Electricity | 50 kWh paid for, 45 kWh into the battery |

## How it is calculated

- **Energy into the battery** = battery size × (target − start) ÷ 100
- **Energy you pay for** = energy into the battery ÷ charging efficiency
- **Cost** = energy you pay for × price per kWh + session fee
- **Time** = energy you pay for ÷ charging power
- **Added range** = energy into the battery ÷ consumption

If you tick "Official figure", or use MPGe, the added range is the energy you pay for ÷ consumption, because these figures already count charging losses. One mile is 1.609344 km, and 100 MPGe is 33.7 kWh per 100 miles.

## What you can enter

Only the battery size is required. Cost, range and time each appear once you fill in what they need.

- **Battery size:** the usable capacity, from 0.1 to 1000 kWh.
- **Battery levels:** 0 to 100%. They start at 20% and 80%, and an empty field counts as that. `0.8` without a percent sign is refused, because it could be 0.8% or 80%.
- **Price per kWh:** from 0 to 1,000,000, with or without a sign or code such as `$`, `€` or `GBP`. Nothing is converted between currencies. Write pence, cents and öre as `28p`, `17 ct` or `89 öre`. A plain 5 or more is refused, because `17` could be cents, pence or yen. With `$`, `€` or `£` it is used, with a warning, and so is 10 or more in `kr`.
- **Charger power:** from 0.1 to 1000 kW. You can also type the volts and amps of a single phase, such as `240 V 32 A`. For three phases enter kW: 16 A is 11 kW and 32 A is 22 kW.
- **Most the car accepts:** the car's own limit for this kind of charger. The lower of the two powers counts.
- **Consumption or range:** 0.1 to 1000; for Wh/km and Wh/mile 2 to 5000, for MPGe 1 to 1000, for the range on a full battery 5 to 5000. A unit typed with the number, such as `18 kWh/100 km`, is used instead of the one in the list, and a note says so.
- **Electricity that reaches the battery:** 50 to 100%. It starts at 90%, and an empty field counts as that. For losses of 10%, enter 90.
- **Fixed fee:** added once per session, from 0 to 1,000,000, in the same currency as the price. It needs a price.
- **Commas and points:** `7,4` is read as 7.4, and a note says so. Where `1,500` or `1.500` could be 1500 or 1.5, the reading that fits the limits is used; if both fit, it is refused. As a price, `1,500` is 1.5 in currencies such as the euro and pound and otherwise refused; as a fee it is always refused.

Each field takes one number of at most 100 characters: no sums, no ranges, no exponents, nothing negative.

## Limits

- The time assumes the same power from start to end. Above 22 kW (DC fast charging) cars slow down, most of all above about 80%, so it takes longer. Enter the average power, not the peak.
- Cold weather is not included. It makes charging slower and increases consumption.
- The tool does not look up electricity prices or car models.
- Prices per minute are not supported. With a cheaper night rate, calculate each part of the session on its own and add them.

## FAQ

<details>
<summary>How much does it cost to charge an electric car?</summary>

Multiply the energy you add by the price per kWh, and allow for losses. For a 75 kWh battery at $0.17 per kWh, a full charge from 0 to 100% costs $14.17 when 90% of the electricity reaches the battery. The result shows this empty-to-full cost for your own numbers too.

</details>

<details>
<summary>Why do I pay for more electricity than the battery gets?</summary>

The car's charger, the cables and the battery turn part of the electricity into heat, and the car's electronics run while it charges. About 90% reaching the battery is a common figure for a wall box. A household socket is often lower, and DC fast charging somewhat higher. Enter 100 to ignore losses.

</details>

<details>
<summary>How long does it take to charge at home?</summary>

It depends on the power. Adding 45 kWh with 10% losses takes about 6 h 45 min at 7.4 kW, 4 h 33 min at 11 kW and 35 h 43 min at 1.4 kW from a US household socket.

</details>

<details>
<summary>Which consumption should I use, the car's display or the official one?</summary>

The display shows what you really use, and it counts only energy from the battery. Leave the box unticked for it. Official EPA and WLTP figures are measured at the socket, so they already include charging losses. Tick the box for them, or the losses are counted twice.

</details>

<details>
<summary>My charger has 22 kW. Why does my car charge at 11 kW?</summary>

On AC, the car's built-in charger sets the limit, and many cars accept at most 11 kW or 7.4 kW. Enter that in "Most the car accepts" and the time is calculated with it.

</details>

<details>
<summary>What is the difference between kW and kWh?</summary>

kW is power, the speed of charging. kWh is energy, what the battery holds and what you pay for. A charger of 11 kW delivers 11 kWh in one hour.

</details>
