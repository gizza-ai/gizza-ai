## Examples

| Fixed costs | Price | Variable cost | Break-even units | Break-even revenue |
|---|---|---|---|---|
| `18000` | `100` | `20` | 225 | 22,500 |
| `8000` | `5.50` | `2.20` | 2,425 (2,424.2424 rounded up) | 13,333.33 |
| `1200 + 450 + 300` | `50` | `12 + 2.9% + 0.30` | 54 (53.7931 rounded up) | 2,689.66 |
| `6000` | `100` | `30%` | 86 (85.7143 rounded up) | 8,571.43 |

## Formulas

- **Contribution margin per unit** = price − variable cost per unit
- **Break-even units** = fixed costs ÷ contribution margin, rounded up to whole units
- **Break-even revenue** = fixed costs × price ÷ contribution margin
- **Units for a target profit** = (fixed costs + target profit) ÷ contribution margin
- **Margin of safety** = expected sales − break-even sales

**Worked example:** fixed costs are 18,000 a month, the price is 100 and each unit costs 20. Every sale leaves 80 for the fixed costs, so you break even at 18,000 ÷ 80 = 225 units, or 22,500 of revenue. If you expect to sell 300 units, you make 75 × 80 = 6,000 profit, and sales can fall by 75 units (25%) before you lose money.

## What you can enter

- **Same period:** fixed costs, target profit and expected units must all be for the same period, such as one month. Price and variable cost are for one unit.
- **Fixed costs:** one amount, or up to 20 amounts with `+` between them.
- **Price:** without sales tax or VAT, and after discounts. It must be higher than the variable cost.
- **Variable cost:** the cost of one more unit, not the total. `40%` is 40% of the price. You can add up to 20 amounts and percentages, as in `12 + 2.9% + 0.30`. Enter `0` if there is none.
- **Target profit:** an amount before tax, not a percentage.
- **Expected units:** a number of units, not revenue. Decimals work, for example for hours.
- **Numbers:** `1,234.50`, `1.234,50` and `50k` work. `1,500` is read as 1500 and `12,5` as 12.5, and a note says so. `1.500` is refused, because it could be 1500 or 1.5; write `1500` or `1.5000`. `M` is refused too, because it can mean a thousand or a million. No plain spaces inside a number, no ranges, no "per month" and no cents such as `50c`.
- **Currency:** optional, as a sign or code (`$`, `€`, `GBP`), and the same in all fields.

## Limits

- One product with one price. There are no quantity discounts, no fixed costs that rise in steps and no mix of products.
- Nothing negative. At most 12 digits before the decimal point, 6 decimals and 200 characters per field. A result of more than 10^15 units is refused.
- Totals are rounded to 2 decimals, or to the decimals of the currency, such as 0 for JPY and 3 for KWD.
- The break-even revenue is for the exact number of units. If that is not a whole number, the revenue for the rounded units is shown next to it.
- The lowest price without a loss is rounded up to the next cent, or finer if your price has more decimals.

## FAQ

<details>
<summary>Which costs are fixed and which are variable?</summary>

Fixed costs stay the same whether you sell 1 unit or 1,000: rent, salaries, insurance, software. Variable costs come with each unit: material, packaging, shipping, card fees, commissions. Split mixed costs, such as a phone plan with a base fee and usage.

</details>

<details>
<summary>What does "no break-even point" mean?</summary>

The variable cost is as high as the price or higher, so every sale adds nothing or loses money. Selling more does not help. Raise the price or lower the variable cost. Also check that you entered the cost of one unit and not the total. If you fill in the expected units, the message includes the lowest price that works.

</details>

<details>
<summary>Why is break-even revenue not exactly units times price?</summary>

You can only sell whole units, so the units are rounded up. The revenue is calculated with the exact number. With 8,000 of fixed costs and a margin of 3.30, that is 2,424.24 units and 13,333.33 of revenue. The 2,425 units you need to sell bring in 13,337.50.

</details>

<details>
<summary>How do I plan for a profit after tax?</summary>

Divide the profit you want by 1 minus the tax rate, and enter the result as the target. For 24,000 after 40% tax, enter 24,000 ÷ 0.6 = 40,000.

</details>

<details>
<summary>Can I aim for a profit margin instead of an amount?</summary>

Yes. Add the margin to the variable cost as a percentage and leave the target empty. For a profit of 10% of revenue with a unit cost of 20, enter `20 + 10%`. The break-even point is then where you make that margin.

</details>

<details>
<summary>What if I sell several products?</summary>

If the mix is stable, use averages per sale: the average price and the average variable cost, weighted by how many you sell of each. The result is the total number of units of all products together.

</details>

<details>
<summary>How long does it take to earn back an investment?</summary>

Enter the investment as fixed costs, and what you sell in one month as expected units. Divide the break-even units by the monthly units. If you also have monthly fixed costs, first subtract them from the monthly contribution margin.

</details>
