## How to use it

1. **Holdings:** one per line, as a name and a value (`Stocks, 70000`) or as shares and a price (`VTI, 120 @ 250.50`). You can also paste two columns from a spreadsheet.
2. **Target allocation:** the same names with the percentages you want: `Stocks 60%, Bonds 30%, Cash 10%`. Or write `60/30/10` for the order of your holdings.
3. **Optional:** money you want to add (`5000`) or withdraw (`-2000`) at the same time, trading without selling, or whole shares only.

The trades add up to the cent. Sells come first, because they pay for the buys.

### Example

```text
Holdings            Targets
Stocks, $70,000     Stocks 60%
Bonds, $20,000      Bonds 30%
Cash, $10,000       Cash 10%
```

The result is:

```text
Sell $10,000.00 of Stocks
Buy $10,000.00 of Bonds

Total: $100,000.00

Holding        Now   Now %  Target %       Trade      After  After %
Stocks   70,000.00  70.00%    60.00%  -10,000.00  60,000.00   60.00%
Bonds    20,000.00  20.00%    30.00%  +10,000.00  30,000.00   30.00%
Cash     10,000.00  10.00%    10.00%        0.00  10,000.00   10.00%
```

## How it works

New total = value of all holdings + money added (or − money withdrawn).

Trade = new total × target % − current value. A positive number is a buy, a negative one a sell.

### Without selling

With "Only invest the new money", nothing is sold. The money goes to the holding that is furthest behind, compared with the size of its target, until it is level with the next one. Then both get more, and so on. A withdrawal works the other way round: it comes from the holdings that are furthest ahead. The targets may then not be reached, and when you add money the result says how much it would take.

For example, with $52,000 in stocks, $22,000 in bonds and $6,000 in gold, targets of 60/30/10 and $4,000 to invest, bonds and gold get $2,000 each.

### Whole shares

Each holding goes to the number of shares nearest to its target, as far as the money allows. You never spend more than you have.

- **Sells:** another share is sold only if that brings the holding closer to its target. With 3 shares at $600 and a target of $1,680, nothing is sold: $1,800 is closer than $1,200.
- **Buys:** the holdings that are furthest behind go first. Money that cannot buy a useful share is shown as left over. If the sells bring in too little for all buys, some holdings stay below their target.
- **Withdrawals:** if the nearest numbers of shares do not bring in enough, more is sold. A note tells you if a holding then ends further from its target than before.

A note also lists holdings that end more than 1 percentage point from their target; with "Only invest the new money", see the table instead. Whole shares only work for holdings written as shares @ price. If you sell a holding completely, a part of a share is sold too.

## What you can enter

| What | How |
| --- | --- |
| Something you do not own yet | `BND, 0 @ 72.10`, or only a target for it |
| Sell all of it | a target of `0%` |
| Rebalance by asset class | use the class as the name; lines with the same name are added up |
| Targets next to the holdings | `Stocks, 70000, 60%`; leave the second field empty |
| Large numbers | `70,000`, `70 000` or `70k` |
| Decimal comma | `Stocks; 70.000,00`: put a semicolon or a tab after the name, not a comma |
| Currency | `$70,000`, `€70000` or `70000 CHF`; one currency for everything |

### Numbers and names that can be read in two ways

- `1,500` is read as 1500, and the result says so where it is unclear.
- `1,5` as money to add is read as 1.5, with a note.
- `1.500` as a value is refused, because it could be 1500 or 1.5, unless your other numbers settle it. As a number of shares or a price it is 1.5, with a note where that is unclear.
- `Stocks, 70000, 60` is refused. Write `60%` for a target, or `@` between shares and price.
- `S&P 500,100` could be S&P 500 with 100, or S&P with 500,100. Put a space after the comma that ends the name.
- `Stocks 33,3%` is refused in a target. Write `33.3%`.
- `Stocks 0.6, Bonds 0.4` is read as 60% and 40%, with a note.
- A first line with column names, such as `Name, Value`, is left out, with a note.
- A holding without a target is an error. To sell all of it, write `0%`.

## Limits

- Prices are not looked up. Enter today's values.
- Taxes, fees and spreads are not included. Selling can cost tax; check that first.
- The targets must add up to 100%. From 99.75% to 100.25% they are scaled to 100%, with a note.
- Loans, margin debt and short positions (negative values) are not supported.
- At most 200 holdings, 20,000 characters per field and 100 characters per name. Every number must be below 1,000,000,000,000. A withdrawal must be less than the total value.
- Amounts are rounded to cents; yen, won and dong to whole units, with a note if you enter decimals. `¥` means yen; for yuan write `CNY`. Money to add or withdraw can have at most 2 decimals, and none in yen, won or dong.
- This is arithmetic, not financial advice.

## FAQ

<details>
<summary>How do I rebalance without selling anything?</summary>

Enter the money you want to invest and choose "Only invest the new money, or only sell to withdraw". If that is not enough to reach your targets, the result shows the amount that would be. With $70,000 in stocks and $30,000 in bonds, a 60/40 target takes $16,666.67 of new money, all in bonds.

</details>

<details>
<summary>When should I rebalance?</summary>

Common rules are once or twice a year, or when a holding is about 5 percentage points away from its target. Compare the "Now %" and "Target %" columns to see how far you are.

</details>

<details>
<summary>I have several funds for one asset class. What do I enter?</summary>

To get one trade per class, use the class as the name on each line: `Stocks, 40000` and `Stocks, 30000` are added up. You then choose which fund to trade. To get a trade for each fund, give each its own name and target.

</details>

<details>
<summary>Why is some money left over?</summary>

You chose whole shares. The money left is not enough for another share, or another share would bring a holding further from its target. Turn off "Whole shares only" if your broker sells parts of shares.

</details>

<details>
<summary>Why does another calculator split new money differently?</summary>

Some calculators divide new money in proportion to how much each holding is short in money. This one first helps the holding that is furthest behind relative to its target. With enough new money, both give the same result.

</details>
