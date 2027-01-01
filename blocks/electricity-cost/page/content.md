## Example

A 1500 W heater runs 3 hours a day, every day, and a kWh costs $0.17:

| | Electricity | Cost |
|---|---|---|
| Per day | 4.5 kWh | $0.765 |
| Per month | 136.88 kWh | $23.27 |
| Per year | 1,642.5 kWh | $279.23 |

## How it is calculated

- **kWh on a day of use** = watts × quantity × hours × duty cycle ÷ 1000
- **kWh per year** = kWh on a day of use × days of use in a year
- **Cost** = kWh × price per kWh

This is the method of the US Department of Energy. A year is counted as 365 days. A month is one twelfth of that, 30.42 days, so a bill for exactly 30 days is about 1% lower. If something is not used every day, the monthly and yearly costs count only the days of use.

Amounts are rounded to the decimals of the currency. Small ones get more, so that at least three digits count: 60 W at $0.20 costs $0.012 per hour, not $0.01.

## What you can enter

- **Power:** what the appliance draws while it runs, from 0.01 W to 100 kW. A plain number is watts, but below 10 it needs a unit, because `2` could be 2 W or 2 kW, and from 10 to 22 a note says how it was read. Volts and amps such as `120 V 1.5 A` work too, from 90 to 280 V.
- **Name:** you can put one in front of the power, as in `Heater: 1500 W`. At most 60 characters.
- **Energy label:** instead of the power you can enter `300 kWh/year`, up to 1,000,000. That already counts the time, so the hours can stay empty. `kWh/month`, `kWh/week` and `kWh/day` also work. The `kWh/1000 h` on the label of a lamp or screen is its power: `9 kWh/1000 h` is 9 W, so that one needs the hours.
- **Hours per day:** from 1 second to 24 hours, such as `3 h`, `45 min`, `1 h 30 min` or `24/7`. A plain number is hours; from 10 up to 24 a note says so, because it could be minutes. `1:30` is 1 h 30 min and `1.30` is 1.3 hours; a note says so.
- **Price per kWh:** from 0 to 1,000,000, with or without a sign or code such as `$`, `€` or `GBP`. Write cents and pence as `17 ct` or `28p`. A plain 5 or more is refused, because `30` could be cents, pence or yen, and so is 5 or more in `$`, `€`, `£`, AUD, CAD, CHF, NZD or SGD. From 1 to 5 a note asks you to check. Other currencies need their sign or code, such as `JPY 31`. Three decimals work, as in `1.875 kr`, but without a currency or with `$`, `1.875` is refused, because it could be 1875 pesos; write `1.8750`. `JPY 1,500` is refused too. In currencies with small units, `VND 1,901` is 1901. Nothing is converted.
- **How many:** a whole number from 1 to 10,000.
- **Days of use:** `5/week`, `20/month`, `120/year` or `weekdays`. Empty means every day, and so does 30 or more per month. A plain number up to 31 is refused, because it could be per week, month or year.
- **Part of the time it really runs:** `33%` or `1/3`, from 0.1% to 100%. Empty means 100%. `0.33` is refused, because it could be 0.33% or 33%.
- **More appliances:** they are added to the first one. To use only the list, leave the power and hours above empty (on the command line, pass them as `power= hours_per_day=`). One per line, as `name: power, hours, quantity, days, part of the time`, for example `Lamps: 10 W, 5 h, x6, 5/week, 50%`. Only the power and the hours are needed, or kWh per year. Each number needs its unit, and commas go between the values. A fraction such as `1/3` is a part of the time, and a note says so. `3/7`, `20/30` or `73/365` is refused, because it could be days per week, month or year. The three fields for quantity, days and part of the time do not apply to these lines. At most 200 lines, 20,000 bytes, and 60 characters per name.
- **Commas and points:** `1,500 W` is 1500 W and `1,5 kW` is 1.5 kW, each with a note. `1.500 W` is refused, because it could be 1500 or 1.5.

Each field takes at most 100 characters: no sums, no ranges, no exponents, nothing negative.

## Limits

- The tool does not know electricity prices. Take the price per kWh from your bill, including taxes.
- Fixed daily or monthly charges are not included. You pay them whether the appliance runs or not.
- With different day and night rates, calculate each part on its own and add them.
- The power on the label is usually the highest. A plug-in meter gives a better figure.

## FAQ

<details>
<summary>How do I work out the cost of running an appliance?</summary>

Multiply the watts by the hours of use and divide by 1000. That gives the kWh. Multiply it by your price per kWh. A 100 W television that runs 5 hours uses 0.5 kWh, which costs 7.5 cents at 15 cents per kWh.

</details>

<details>
<summary>Why is the cost of my fridge too high?</summary>

A fridge is plugged in for 24 hours, but its compressor switches on and off. The US Department of Energy suggests dividing the time by three. Enter `24 h` and `1/3`, or better, enter the kWh per year from the energy label as the power. The same goes for freezers, air conditioners and heaters with a thermostat, but their share depends on the weather and the setting.

</details>

<details>
<summary>What does 1 kW cost per hour?</summary>

An appliance of 1 kW uses 1 kWh in one hour, so one hour costs exactly your price per kWh. The result for a single appliance shows the cost per hour switched on.

</details>

<details>
<summary>Where do I find the watts?</summary>

On the label at the back or bottom of the appliance, on its charger, or in the manual. If it shows only volts and amps, enter both, such as `120 V 1.5 A`. That is the highest power, so the real use is often lower. For an air conditioner, use the electrical input in watts, not the cooling power in BTU.

</details>

<details>
<summary>How do I count standby power?</summary>

Add it as another appliance. For a television that is on for 4 hours and takes 0.5 W on standby, add the line `TV standby: 0.5 W, 20 h`.

</details>

<details>
<summary>Is my price in cents or in dollars?</summary>

Both work if you write the unit: `17 ct` and `$0.17` are the same price. A plain `0.17` is read as whole currency. A plain `17` is refused, so that you do not get a cost that is 100 times too high.

</details>
