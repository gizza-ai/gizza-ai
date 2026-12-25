## Example

You invest $10,000, add $5,000 half a year later, take out $2,000 in the next year, and at the end of 2024 the rest is worth $15,750:

```
2023-01-15, -10000
2023-07-01, -5000
2024-03-29, 2000
2024-12-31, 15750
```

| Result | |
|---|---|
| XIRR | 10.26% per year |
| At that rate over the whole time | 21.12% |
| Net gain | $2,750 |

## How to enter your cash flows

- **Minus is money you paid in:** deposits, purchases, fees. **No sign is money you received:** withdrawals, sales, dividends.
- **Still invested?** Add today's date with the current value as a positive amount in the last line. Without it the result is wrong or an error.
- **One per line:** the date and the amount, or the amount and the date. Two columns copied from a spreadsheet work. Remove other columns; a header line without digits is skipped.
- **Any order.** Amounts on the same day are added up. You need two different dates and at least one amount of each kind.

**Dates:** `2024-01-31` is best. `31 Jan 2024`, `Jan 31, 2024` and `31/01/2024` also work. `03/04/2024` can be 3 April or March 4: choose the order in the list, or another date such as `25/04/2024` decides, and a note says so. Years with two digits only work with the name of the month, such as `31-Jan-24`. Times and UTC offsets are ignored.

**Amounts:** a currency sign or a common code such as `USD` is optional and must be the same everywhere; nothing is converted. `1,500` is read as 1500, with a note where that is unclear. `1.500` is refused unless another amount shows which mark is the decimal one. A decimal comma (`12,50`) needs a semicolon, a tab or a space after the date. `(500)` is read as −500. Percentages, exponents and short forms such as `5k` are refused.

## How it is calculated

XIRR is the yearly rate at which all cash flows, brought back to the first date, add up to zero:

**Sum of amount ÷ (1 + rate)^(days ÷ 365) = 0**

The days are counted from the first date. A year always has 365 days, as in Excel's `XIRR`, also in leap years. That is why a 10% gain from 2024-01-01 to 2025-01-01, which is 366 days, gives 9.97%.

There is no formula that gives the rate directly. This calculator does not need a starting guess: it splits the range from −99.9999999% to 1,000,000,000% into sections that contain at most one solution each, and searches every section.

## Limits

- Up to 2,000 cash flows and 100,000 characters. Amounts below 1,000,000,000,000, rounded to 8 decimals. Years 1800 to 2400.
- If the amounts change between minus and plus more than once, several rates can fit, or none. All rates are then listed, and the one closest to 10% is shown first. None of them is a reliable measure of the return.
- For less than a year, the yearly rate assumes that the same return goes on for a full year. A note shows the return for the actual time.
- Taxes and inflation are not included. This is arithmetic, not financial advice.

## FAQ

<details>
<summary>What is the difference between XIRR and IRR?</summary>

IRR assumes the same time between all cash flows, such as exactly one year or one month. XIRR uses the actual dates, so it fits deposits and withdrawals at any time.

</details>

<details>
<summary>Is XIRR the same as the money-weighted return?</summary>

Yes, as a yearly rate. It depends on when you paid in: more money invested before a good period raises it. A time-weighted return leaves the effect of your deposits out and is used to judge a fund manager. The two can be quite different for the same investment.

</details>

<details>
<summary>Why does Excel show #NUM! or another rate?</summary>

Excel starts from a guess, 10% if you give none, and stops with `#NUM!` if it finds nothing after 100 tries. It also shows `#NUM!` if a date is before the first one in the list. This calculator sorts the dates and searches the whole range. If it lists several rates, Excel can stop at any one of them, depending on the guess.

</details>

<details>
<summary>Can XIRR be negative?</summary>

Yes, if you got back less than you paid in. If you received nothing at all and the investment is worth nothing, the return is −100%, and there is no rate to calculate.

</details>

<details>
<summary>Can I use it for a loan?</summary>

Yes. Enter the loan you received as a positive amount and your payments with a minus. The result is the yearly cost of the loan, including any fees you add to the payments.

</details>
