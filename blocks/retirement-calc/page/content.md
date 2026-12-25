## Example

You are 35, have 50,000 saved, add 500 a month and want to retire at 65. With a 6% return, 3% inflation and a 4% withdrawal rate:

| Result | At age 65 | In today's money |
|---|---|---|
| Savings | 774,431 | 319,055 |
| Income in the first year | 30,977 | 12,762 |
| Income per month | 2,581 | 1,064 |

Of the 774,431, you paid in 180,000 and 544,431 is growth. The money lasts to at least age 95. For an income of 40,000 a year in today's money, enter that as well: you would need 2,427,262 at age 65, which takes 2,196.06 a month instead of 500.

## How it is calculated

- **Until retirement:** every month the savings grow by one month of return, then your contribution is added. Yearly contributions are added at the end of each year.
- **Today's money** = future amount ÷ (1 + inflation) ^ years
- **First year's income** = savings at retirement × withdrawal rate
- **In retirement:** a twelfth of that income is taken at the start of each month. After each year the amount rises with inflation, whatever the balance is. The rest keeps growing.
- **Savings needed for a goal** = income you want, in the prices at retirement ÷ withdrawal rate

The end of the result lists every assumption that was used.

## What you can enter

- **Ages:** whole years from 0 to 100, not years of birth. If you are already retired, enter the same age twice. The age the money should last to can be up to 120.
- **Contribution:** an amount, not a percentage of salary, including what your employer adds. For a payment every two weeks, multiply it by 26 and choose "Every year". It stays the same amount for all years unless you set a yearly raise of up to 50%.
- **Return:** from -50% to 50% a year, before inflation and after fees. If you leave the return in retirement empty, the first return is used there too.
- **Inflation:** from -10% to 50%. It does not raise your contributions.
- **Withdrawal rate:** from 0.1% to 100%, for the first year.
- **Income you want:** per year, before tax and in today's money. First subtract pensions and state benefits. For a monthly amount, multiply it by 12.
- **Percentages:** `6`, `6.5` and `6%` work. `0.07` is refused, because it could be 0.07% or 7%; write `7`, or `0.5%` for half a percent.
- **Amounts:** `1,234.50`, `1.234,50`, `50k` and `1.2M` (million) work. `1,500` is read as 1500 and `12,5` as 12.5, and a note says so. `1.500` is refused, because it could be 1500 or 1.5. No sums, no ranges, no plain spaces inside a number, no "per month", nothing negative.
- **Currency:** optional, as a sign or code (`$`, `€`, `GBP`), and the same in all fields.

An empty field uses the usual value: 6% return, 3% inflation, a 4% withdrawal rate, age 95, no yearly raise and no contributions. Only your ages and savings are required; enter `0` if you have no savings yet.

## Limits

- The return is the same every year. Real markets go up and down, and bad years early in retirement can use up the money much sooner. Try a lower return as well.
- Taxes, fees, pensions, state benefits and one-time costs are not included.
- Your birthday is taken to be today, so results are for whole years from now.
- At most 12 digits before the decimal point, 6 decimals and 100 characters per amount. Results of more than 10 trillion (10^13) are refused.
- Large results are shown without cents. This is an estimate, not financial advice.

## FAQ

<details>
<summary>What withdrawal rate should I use?</summary>

4% is a common starting point. It comes from US studies of past stock and bond returns over 30 years of retirement. For a longer retirement, or to be careful, try 3% or 3.5%. A higher rate gives more income now, and the result shows the age at which it would run out.

</details>

<details>
<summary>Why is the amount in today's money so much lower?</summary>

Prices rise in the years before you retire. At 3% inflation they are about 2.4 times as high after 30 years, so 774,431 then buys what 319,055 buys now. Compare that second number with what you spend today.

</details>

<details>
<summary>Is the return before or after inflation?</summary>

Before inflation, which is how fund returns are usually quoted. If you only have a return after inflation, enter it, set inflation to `0`, and read all results in today's money. Your contributions are then assumed to rise with inflation.

</details>

<details>
<summary>Why does another calculator give a different result?</summary>

The most common reason is how the yearly return is split over the months. Here 6% means 6% over a full year. Many calculators divide it by 12 and compound monthly, which is 6.17% over a year. Choose "Divided by 12 and compounded monthly" to compare. Other reasons are the time of the contributions (here at the end of each month) and yearly raises.

</details>

<details>
<summary>The goal says I am short, but the money lasts. How can that be?</summary>

They answer two questions. The savings needed follow from your withdrawal rate, which leaves a reserve. How long the money lasts follows from your returns, which are assumed to be the same every year. If you accept less reserve, raise the withdrawal rate.

</details>

<details>
<summary>How do I include a pension or Social Security?</summary>

Subtract it from the income you want. If you need 50,000 a year and expect 20,000 from a pension, both in today's money, enter 30,000.

</details>
