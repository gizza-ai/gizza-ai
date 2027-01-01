## Examples

**Two groups.** Enter `control 10000 200` and, on the next line, `B 10000 250`. That means 200 conversions among 10,000 visitors, and 250 among 10,000. The result:

- The rates are 2% and 2.5%: a difference of **+0.5 percentage points**, and a relative lift of **+25%**.
- The p-value is **0.01713**, so the difference is significant at 95% confidence.
- The 95% interval of the lift goes from **+4.0% to +50.2%**. The real lift can be much smaller or larger than 25%.

**Three variants.** Add `C 10000 215` and `D 10000 265`. Every extra comparison is another chance of a false positive, so the p-values are corrected. The one of B goes from 0.01713 to **0.03425**, still significant. C (corrected p = 0.4568) is not significant, and D (0.006866) is.

**A small test.** For `control 35 1` and `B 40 8`, the z-test is not reliable, so Fisher's exact test is used: **p = 0.03167**.

## What to enter

Write one group per line, or put semicolons between them: a name, the visitors, then the conversions. Names are optional. You can also:

- write `control 200/10000` or `control 200 of 10000`;
- paste a table from a spreadsheet. If its first line has headings, such as `group,conversions,visitors`, the columns can be in any order;
- give a rate instead of the conversions: `B 10000 2.5%`.

The control is the group called control, control group, original or baseline, or else the first one. You can also enter its name.

### Input that can be read in two ways

- **`200 10000`** without a heading: the first number is for the visitors, so this is an error. Add the heading `group, conversions, visitors` if your numbers are in that order.
- **`1,500`** is read as 1500, with a note. But `control,1,500,200` is an error, because its commas can separate digits or numbers.
- **`1.500`** is an error: it could be 1500 or 1.5.
- **`Variant 2 500 20`** is an error: it could be Variant 2 with 500 visitors, or Variant with 2,500. Write `Variant 2, 500, 20`.
- **`2.5%`** of 10,000 visitors is read as 250 conversions. Every count from 245 to 255 rounds to 2.5%, and a note says so. `2.5%` of 10 visitors is an error, because no whole number rounds to it.
- **Confidence level:** `0.95` is read as 95%. A significance level of 5% is a confidence level of 95%.

## How it is calculated

- **Test:** the two-proportion z-test with the pooled standard error, without continuity correction. This is the same as a chi-square test of the 2 × 2 table, and the same as `prop.test` in R with `correct = FALSE`.
- **Interval of the difference:** the difference plus or minus z times the unpooled standard error (Wald).
- **Interval of the lift:** from the logarithm of the ratio of the two rates.
- **Small counts:** if fewer than 5 conversions, or 5 visitors who did not convert, would be expected in a group, Fisher's exact test replaces the z-test. The interval of the difference is then Newcombe's. Newcombe's interval is also used if a rate is 0% or 100%.
- **Several variants:** each one is compared with the control. Holm's correction keeps the risk of any false positive at or below 5% (at 95% confidence). The intervals are not corrected. You can switch the correction off.
- **Traffic split:** a chi-square test compares the visitors with the split you planned. Without a planned split, equal groups are assumed. A p-value below 0.01 gives a warning (sample ratio mismatch).

## Limits

- One control and up to 10 variants. Counts are whole numbers up to 10^12. Confidence level: 50% to 99.9999%.
- At most 5,000 characters for the groups, 60 for a name and 200 for each other field.
- Count each visitor once, even after several conversions. Conversions cannot be more than visitors.
- The lift is not defined if the control has no conversions. It has no interval if a variant has none, or if everyone converted in both groups.
- The result is valid for one look at a finished test, not for repeated looks at a running one.
- Not included: Bayesian probabilities, sequential tests, and averages such as revenue per visitor.

## FAQ

<details>
<summary>What does the p-value mean?</summary>

Suppose the variant makes no difference at all. The p-value is the chance of still seeing a difference at least as large as yours. It is not the chance that the variant is better, or that the result is wrong.

</details>

<details>
<summary>What is the difference between percentage points and relative lift?</summary>

From 2% to 2.5% is a rise of 0.5 percentage points. It is also a relative lift of 25%, because 0.5 is a quarter of 2. Reports often give only the lift, which sounds larger.

</details>

<details>
<summary>My result is not significant. Are both versions equally good?</summary>

Not necessarily. The test may have been too small to see the difference. Look at the interval: if it goes from -10% to +15%, both a clear loss and a clear gain are still possible.

</details>

<details>
<summary>Should I use a one-sided or a two-sided test?</summary>

Two-sided, in most cases, because a change can also do harm. A one-sided test only looks for a higher rate and then needs less evidence. Choose it before the test, not after you have seen the numbers: that would halve the p-value without any new evidence.

</details>

<details>
<summary>Can I stop the test as soon as it is significant?</summary>

No. If you look every day and stop at the first significant result, you will find differences that are not there much more often than 5% of the time. Decide the number of visitors first, and test once.

</details>

<details>
<summary>What does a traffic split warning mean?</summary>

The groups differ in size by more than chance explains. Common causes are a redirect that loses visitors, a tracking error, or bots that were filtered out of one group only. Find the cause first, because the same error can also distort the conversion rates.

</details>

<details>
<summary>Why does another calculator give a different p-value?</summary>

It may use a continuity correction, as R does by default: then the first example has p = 0.01947. It may also use a one-sided test (0.008563), or the unpooled standard error for the test.

</details>
