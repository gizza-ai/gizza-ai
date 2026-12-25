## Example

You invest $10,000, sell three years later and get $12,500 back:

| Result | |
|---|---|
| Profit | $2,500 |
| ROI | 25.00% |
| Annualized ROI | 7.72% per year |
| Simple average | 8.33% per year |

## How it is calculated

- **Profit** = total returned − amount invested
- **ROI** = profit ÷ amount invested
- **Annualized ROI** = (total returned ÷ amount invested)^(1 ÷ years) − 1

The annualized ROI is the steady yearly growth, with each year building on the last, that leads to the same result. Use it to compare investments held for different lengths of time. The simple average only divides the ROI by the years and is always shown separately.

A month counts as 1/12 of a year and a day as 1/365. Between two dates, the days are counted and divided by 365, as in Excel's `XIRR`. Leap days therefore make three calendar years slightly more than 3; enter `3` years as the period if you want exactly that.

## What you can enter

- **Amount invested:** the total you paid, above 0. Add buying fees and later payments, such as repairs on a house.
- **Amount returned:** everything you got back, including the amount you invested. If you still hold the investment, use its value now. Add dividends, interest or rent and subtract selling fees. 0 is a total loss.
- **Only the profit:** if you know the gain instead, enter it as the amount returned and choose "Only the profit or loss" in the list. Write a loss with a minus, such as `-2500`; `(2,500)` is also read as a loss. If the other choice looks more likely, a note says so.
- **Held for:** from 1 day to 200 years. Choose the unit in the list or type it: `18 months`, `90 days`, `1 year 6 months`. A typed unit is used instead of the one in the list, and a note says so. `1.6` years is 19.2 months, not 1 year and 6 months. Leave it empty to see only the ROI.
- **Dates:** use them instead of the period. If you fill in both, they must agree within 3 days, and the period is used.

Each amount is one number below 10^12 with at most 8 decimals and 100 characters: no sums, ranges, percentages or exponents. `5k`, `5m` (million) and `5bn` work. A currency sign or code is optional; it must be the same everywhere, and nothing is converted.

`1,234.50` and `1.234,50` both work. `1,500` is read as 1500 and `12,5` as 12.5, with a note where it is unclear. `1.500` is refused, because it could be 1500 or 1.5.

## Limits

- The annualized ROI is for one payment in and one total back. If you added or took out money at different times, you need the internal rate of return (IRR).
- For less than a year, the yearly figures assume that the same return goes on for a full year. A note reminds you of that.
- An annualized ROI above 1,000,000% per year is not shown.
- Taxes, inflation and risk are not included. This is arithmetic, not financial advice.

## FAQ

<details>
<summary>What is the difference between ROI and annualized ROI?</summary>

ROI is the gain over the whole time, however long that was. Annualized ROI is the rate per year. A 50% ROI is 8.45% per year if it took 5 years, but only 4.14% per year if it took 10.

</details>

<details>
<summary>Why is the annualized ROI not just the ROI divided by the years?</summary>

Because gains build on earlier gains. An investment that grows 8.33% every year for three years ends up 27% higher, not 25%. Growing 7.72% a year gives exactly 25%. The result shows both figures.

</details>

<details>
<summary>How do I include fees, dividends or rent?</summary>

Add buying fees to the amount invested. Add dividends, interest and rent to the amount returned, and subtract selling fees from it. For example, shares bought for $5,000 with a $20 fee, sold for $5,800 with a $20 fee after paying $150 in dividends: invested $5,020, returned $5,930, an ROI of 18.13%.

</details>

<details>
<summary>Can ROI be negative?</summary>

Yes, when you get back less than you invested. If $8,000 becomes $6,500, the ROI is −18.75%. If everything is lost it is −100%. If you lose more than you invested, for example with borrowed money, the ROI is below −100% and there is no annualized ROI.

</details>

<details>
<summary>What is a good ROI?</summary>

That depends on the time, the risk and the alternatives. Compare the annualized ROI with what a similar investment, or a savings account for the same period, would have given you.

</details>
