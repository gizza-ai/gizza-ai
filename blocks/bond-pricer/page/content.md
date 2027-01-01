## How to use it

1. Enter the **maturity**: a date, or a time such as `10 years`. With a maturity date, also enter the settlement date, the day on which the bond is paid for.
2. Enter the **coupon rate** in percent per year.
3. Enter a **yield** to get the price, or a **price** to get the yield. If you enter both, the price is used and a note shows the price at your yield.
4. Check the number of **coupons per year** and the **day count**. US corporate bonds usually pay twice a year with 30/360. US Treasury notes and bonds use actual/actual.

## Example

A bond matures on 15 November 2017, has a coupon of 5.75% paid twice a year, and is bought on 15 February 2008 at a yield of 6.5%, with 30/360.

- The **clean price** is **94.634362** per 100 of face value. This is the example on the help page of Excel's PRICE function.
- The last coupon was on 15 November 2007, so 90 of 180 days have accrued: 5.75 / 2 × 90 / 180 = **1.4375**.
- The buyer pays the **dirty price**, 94.634362 + 1.4375 = **96.071862**. For a face amount of 1,000 that is 960.72.
- The modified duration is **7.183** years, so if the yield rises by 0.1 percentage points, the price falls by about 0.72%.

## What the results mean

| Result | Meaning |
|---|---|
| Clean price | The quoted price, without accrued interest |
| Accrued interest | The part of the next coupon that belongs to the seller |
| Dirty price | Clean price plus accrued interest: what the buyer pays |
| Yield to maturity | The yearly return if you hold the bond to the end, compounded as often as the coupon is paid |
| Effective annual yield | The same return, compounded once a year: (1 + y/f)^f - 1 with f coupons a year |
| Current yield | Yearly coupon divided by the clean price |
| Macaulay duration | The average time until you get your money, weighted by present value, in years |
| Modified duration | Macaulay duration / (1 + y/f): about the percentage by which the price falls if the yield rises by 1 percentage point |
| Convexity | The second derivative of the price to the yield, divided by the dirty price, in years squared |
| Value of 1 basis point | How much the price falls if the yield rises by 0.01 percentage points |

## The formulas

With f coupons a year, n coupons left, A days accrued and E days in the coupon period, all per 100 of face value:

- **Dirty price** = sum of every payment / (1 + y/f)^(k - 1 + (E - A)/E), for the coupons k = 1 to n.
- **Accrued interest** = coupon / f × A/E.
- **The last coupon period uses simple interest**, as in Excel: dirty price = payment / (1 + (E - A)/E × y/f). LibreOffice compounds here too, so its price differs slightly.
- **If E - A is 0 or less in the last coupon period**, the calendar days until the payment are used instead, with a note. This can happen with every day count except actual/actual, one or a few days before a coupon date. If more coupons follow, E - A is used as it is, because Excel does that too.
- **Convexity** = sum of t × (t + 1) × present value / (f² × (1 + y/f)² × dirty price), with t in coupon periods. In the last coupon period it follows from the simple-interest formula. Some sources show it divided by 100.

The yield is found by bisection, to about 12 digits.

### Input that can be read in two ways

- **`0.065`** as a rate is read as 6.5%, with a note. Write `0.065%` if you mean that.
- **`0.5`** as a rate is an error, because it could be 0.5% or 50%. Write the % sign.
- **`03/04/2035`** is an error, because day and month could be swapped. `2035-04-03` is always clear.
- **`946.34`** as a price per 100 is an error. If it is the price of a bond of 1,000, choose an amount under "The price is".
- **`94,634`** as a price is an error, because the comma could be a decimal comma or a thousands separator.
- **`10`** as maturity is 10 years, with a note. `90 days` and `12 weeks` are errors: enter the date, or a number of months.

## Limits

- Maturity up to 100 years after settlement, dates from 1900 to 2300.
- Coupon from 0% to 100%, yield from -50% to 1,000%, price up to 300 per 100 of face value, redemption from 10 to 200 per 100, face amount from 1 to below 10^12.
- At most 100 characters in each field.
- Coupon dates are not moved for weekends and holidays.
- Not included: callable and floating-rate bonds, inflation-linked bonds, an odd first or last coupon, credit spreads, yield curves, bills quoted at a discount rate, and taxes. This is not financial advice.

## FAQ

<details>
<summary>What is the difference between the clean and the dirty price?</summary>

The clean price is the one that is quoted. The seller has earned a part of the next coupon, and the buyer pays this accrued interest on top. The sum is the dirty price. If your price is the amount on a bill from your broker, it is probably dirty: choose that under "The price is".

</details>

<details>
<summary>Why is the yield not the effective annual yield?</summary>

Bond yields are usually quoted with the compounding of the coupons. A yield of 6.5% on a bond that pays twice a year is 3.25% every half year, which is 6.6056% over a whole year. The result shows both. To compare a bond that pays twice a year with one that pays once a year, use the effective annual yield.

</details>

<details>
<summary>How are the coupon dates found?</summary>

They are counted back from the maturity date. If the bond matures on the last day of a month, every coupon date is a month end: a bond that matures on 31 August also pays on 28 or 29 February. This is the rule of Excel and LibreOffice. A bond that matures on 30 August pays on 28 or 29 February too, and on the 30th in August.

</details>

<details>
<summary>Why does LibreOffice give a slightly different price?</summary>

There are two differences. In the last coupon period LibreOffice compounds, and Excel uses simple interest. With actual/360 and actual/365 LibreOffice counts the calendar days until the next coupon, while Excel takes the days in the period minus the accrued days. This calculator follows Excel in both cases, and a note shows the result with the calendar days.

Microsoft's help page for PRICE describes the calendar days, but the recorded results of Excel 2010 that were used to check this calculator only fit the period minus the accrued days.

</details>

<details>
<summary>Is 30/360 US here the published rule or the count of Excel?</summary>

It is the count of Excel, which LibreOffice shares. The two differ in one case: the coupon period starts at the end of February and the settlement date is the 31st of a month. From 29 February to 31 March 2024 Excel counts 31 days. The published rule (SIFMA) gives 30, because it moves the end of February to day 30 before it looks at day 31. In this case a note shows the accrued interest and the price, or the yield, by the published rule.

</details>

<details>
<summary>Can a yield be negative?</summary>

Yes. If you pay more than all remaining payments together, the yield to maturity is below zero. This happened with many European government bonds. Excel's PRICE refuses a negative yield; this calculator accepts it and uses the same formula.

</details>

<details>
<summary>How do I calculate a zero-coupon bond?</summary>

Enter 0 as the coupon rate. The number of coupons per year then only says how often the yield is compounded. The usual choice in the US is 2.

</details>
