## Examples

**Regular investing or everything at once.** You invest $500 at the start of every month for 10 years and assume a return of 7% a year:

| | You invest | Value after 10 years |
|---|---|---|
| $500 a month | $60,000 | $86,009.44 |
| $60,000 on the first day | $60,000 | $118,029.08 |

**Average cost of real purchases.** You invest $200 four times, at prices of $20, $16, $25 and $20:

| Result | |
|---|---|
| Shares bought | 10 + 12.5 + 8 + 10 = 40.5 |
| Average cost per share | $800 ÷ 40.5 = $19.7531 |
| Average price | $20.25 |
| Value at the last price, $20 | $810 |

## The lump sum wins here. What does that mean?

Nothing about real markets. The projection assumes the same return in every period. If that return is positive, money invested earlier always earns more, so the lump sum always comes out ahead. If it is negative, regular investing always does. Real prices go up and down, and then either can win: enter real prices in the price list to see it.

The comparison also assumes that you have the whole total today. If you invest part of your salary every month, you do not have that choice.

## How it is calculated

- **Return per period:** 7% means 7% growth over a full year. A month is then 1.07^(1/12) − 1 = 0.5654%, not 7 ÷ 12. Choose "Divided by the purchases per year" for the second way, which many spreadsheets and calculators use; 7% then becomes 7.229% over a full year with monthly purchases.
- **Regular investing:** every purchase grows from its own day to the end, and the results are added up. This is the future value of an annuity, `FV` in a spreadsheet.
- **Lump sum:** total × (1 + return per period) ^ number of periods.
- **Start or end:** at the start, you buy the first time today, and the value is one period after the last purchase (`FV` with type 1). At the end, the last purchase is on the final day (type 0).
- **Waiting money** earns nothing, unless you enter an interest rate. The interest is then invested with each purchase and counts as gain.
- **Average cost per share:** total invested ÷ shares bought. This is the harmonic mean of the prices. It is lower than the average price whenever the prices differ, because the same amount buys more shares when they are cheap. It does not mean a profit.
- **Lump sum with a price list:** the whole total buys at the first price.

## What you can enter

- **Amount:** what you invest each time, or the total to be divided equally. `1,234.50`, `1.234,50`, `5k` and `1.2M` (million) work. `1,500` is read as 1500 and `12,5` as 12.5, and a note says so. `1.500` is refused, because it could be 1500 or 1.5. At most 12 digits before the decimal point, 6 decimals and 100 characters.
- **Duration:** up to 100 years, and a whole number of purchases. Five months of weekly purchases are 21.67, so you are asked to choose 21 or 22. A year has 52 weeks here, or 26 periods of two weeks.
- **Return:** from −99% to 1000% a year, after fees. `0.07` is refused, because it could be 0.07% or 7%; write `7`, or `0.5%` for half a percent.
- **Interest on waiting money:** from 0% to 100% a year.
- **Prices:** up to 1,000 prices and 50,000 characters, in the order you bought. One per line, or on one line with a comma and a space, a semicolon or a tab between them. Copy only the price column, without dates; a header without digits is skipped. `20,16` or `100,105,110` without spaces is refused, because it could be one number. `1,500` is read as 1500 and `10.125` as a decimal number, with a note, unless another price shows which mark is the decimal one. Prices must be above 0, with at most 12 digits before the decimal point and 12 decimals.
- **Price now:** values your shares. If it is empty, the last price in the list is used.
- **Currency:** optional, as a sign or code (`$`, `€`, `GBP`), and the same in all fields. Nothing is converted.

Without prices, an empty duration means 10 years and an empty return means 7% a year, and a note says so. If you enter prices as well as a duration and a return, you get both results. They do not affect each other.

## Limits

- No market data: the tool does not look up prices.
- Taxes, fees and inflation are not included. A fixed fee per purchase makes frequent small purchases more expensive.
- Fractions of a share are assumed. If you can only buy whole shares, some money stays over each time.
- Results of more than 1 trillion (10^12) are refused. The table of purchases is shown for up to 100 prices.
- This is arithmetic with your assumptions, not financial advice.

## FAQ

<details>
<summary>Is a lump sum better than dollar-cost averaging in reality?</summary>

Often, but not always. A study by Vanguard found that investing a windfall at once did better about two thirds of the time. Spreading the purchases lowers the risk of investing everything just before a fall. This calculator cannot tell you which one will win.

</details>

<details>
<summary>Why is my average cost lower than the average price?</summary>

You invest the same amount each time, so you buy more shares when the price is low, and these count more. At prices of 20 and 10, 100 buys 5 and 10 shares: 200 ÷ 15 = 13.33, although the average price is 15.

</details>

<details>
<summary>What if I invested different amounts?</summary>

The price list assumes the same amount at each price. For different amounts, divide the total you paid by the number of shares you own.

</details>

<details>
<summary>Why does another calculator or my spreadsheet give a different result?</summary>

Usually because of two settings. Many calculators divide the yearly return by 12, and spreadsheets place payments at the end of the period unless you say otherwise. Choose "Divided by the purchases per year" and "End of each period", and $500 a month for 10 years at 8% gives $91,473.02, the same as `=FV(8%/12, 120, -500)`.

</details>

<details>
<summary>What if I stay invested after the last purchase?</summary>

Both results keep growing at the same rate, so the difference grows with them. Multiply each result by (1 + return) for every further year, for example by 1.07 at 7%.

</details>

<details>
<summary>What yearly return did my purchases earn?</summary>

That depends on the dates, which are not asked for here. The gain shown is for the whole time. For a yearly rate you need the date of each purchase and an XIRR calculator.

</details>
