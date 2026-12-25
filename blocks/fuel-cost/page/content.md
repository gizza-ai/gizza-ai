## Example

You drive 300 miles and back in a car that does 30 mpg (US). A US gallon costs $3.50 and four of you share the cost:

| Result | |
|---|---|
| Distance | 600 miles |
| Fuel used | 20 US gallons (75.71 litres) |
| Fuel cost | $70.00 |
| Per person | $17.50 |
| Per mile | $0.1167 |

## How it is calculated

- **mpg or km/L:** fuel = distance ÷ efficiency
- **L/100 km:** fuel = distance ÷ 100 × consumption
- **Cost** = fuel × price

Miles, kilometres, gallons and litres are converted with 1 mile = 1.609344 km, 1 US gallon = 3.785411784 litres and 1 UK gallon = 4.54609 litres. You can mix them: miles with mpg (UK) and a price per litre is fine. Costs are rounded only at the end, each on its own, so rounded shares may not add up exactly to the total.

## What you can enter

- **Distance:** one way, from 0.001 to 1,000,000 miles or kilometres. Tick "Round trip" to double it.
- **Efficiency:** one number from 0.1 to 1000 (for Wh/km and Wh/mile from 1 to 5000). For a car rated 25 city and 32 highway, enter the combined figure.
- **Price:** for one litre, gallon or kWh, up to 1,000,000. Leave it empty to see only the fuel. A sign or code such as `$`, `€` or `GBP` is optional, and nothing is converted between currencies.
- **Number of trips:** 1 to 1000. For a commute, tick "Round trip" and enter your workdays, such as 22.
- **People sharing the cost:** 1 to 100. Count the driver if they pay too.
- **Units:** choose them in the lists, or type them with the number: `480 km`, `7.5 L/100 km`, `€1.65/L`. A typed unit is used instead of the one in the list, and a note says so.
- **Pence and cents:** write `145.9p` or `189.9 ct`. `145.9` per litre without a sign is refused, because it could be pence, cents or a currency such as yen. This starts at 50 per litre or gallon and 5 per kWh.
- **Commas and points:** `1,234.5` and `1.234,5` work. `1,500` km is read as 1500 and `7,5` as 7.5, and a note says so. `1.500` km is refused, because it could be 1500 or 1.5. A price of `1,599` is 1.599 in euros and 1599 in `JPY`; without a currency or with `$` it is refused, and so is `25.000`.

Each field takes one number of at most 100 characters: no sums, no ranges, no exponents, nothing negative. A cost of more than 10^12 is refused.

## Limits

- Real consumption depends on speed, traffic, load, weather and tyres. The figure from your own trip computer or fuel receipts is better than the official one.
- Tolls, parking, tyres, servicing and insurance are not included.
- The tool does not look up fuel prices, routes or car models.
- A plug-in hybrid uses both fuel and electricity. Calculate the two parts separately and add them.

## FAQ

<details>
<summary>How do I find my car's fuel efficiency?</summary>

Fill the tank and note the odometer. Drive as usual, fill the tank again and note the odometer and the fuel you added. Kilometres driven ÷ litres added is km/L; miles driven ÷ gallons added is mpg. The car's display or its official combined figure also works.

</details>

<details>
<summary>Is my mpg US or UK?</summary>

It depends on where the figure comes from. A UK gallon is about 20% larger than a US gallon, so 30 mpg (US) is 36 mpg (UK). Figures from the United States use the US gallon and figures from the United Kingdom the UK gallon. The two give costs that differ by 20%, so the tool does not guess.

</details>

<details>
<summary>How do I convert mpg to L/100 km?</summary>

Divide 235.215 by mpg (US), or 282.481 by mpg (UK). For example, 25 mpg (US) is 9.41 L/100 km. The result always shows your efficiency in the other units as well.

</details>

<details>
<summary>How do I work out the cost of my commute?</summary>

Enter the distance one way, tick "Round trip" and enter the number of workdays as the number of trips. With 12 miles each way, 45 mpg (UK), 145.9p per litre and 22 days, it is £77.82 a month.

</details>

<details>
<summary>Does it work for electric cars?</summary>

Yes. Choose one of the electric units, such as kWh/100 km or miles/kWh, and enter the price per kWh. With 18 kWh/100 km and €0.30 per kWh, 200 km costs €10.80. Some energy is lost while charging. If your figure comes from the car's display, you will usually pay somewhat more than the result.

</details>

<details>
<summary>What does MPGe mean?</summary>

Miles per gallon of gasoline equivalent. The US EPA counts 33.7 kWh of electricity as one US gallon, so 100 MPGe is 33.7 kWh per 100 miles.

</details>
