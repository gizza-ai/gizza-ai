## Which fields to fill in

| You have | Fill in | Method |
|---|---|---|
| Mean and standard deviation of a sample | n, mean, sd | t interval |
| Standard deviation known independently of the sample | n, mean, population_sd | z interval |
| A list of measurements | raw data | t interval |
| A count, such as 45 of 100 | n, successes | Wilson score |
| Only a percentage | n, percent | Wilson score |
| A list of yes/no outcomes | raw data | Wilson score |

### Examples

- **Mean:** n = 25, mean = 72.5 and sd = 8.4 give a 95% interval of **69.033 to 75.967**.
- **Proportion:** 45 successes out of 100 give a 95% interval of **0.35615 to 0.54755**, or 35.6% to 54.8%.

## How it is calculated

- **t interval:** mean ± t × sd / √n, with n − 1 degrees of freedom.
- **z interval:** mean ± z × σ / √n.
- **Proportion:** the result lists the limits by all six methods, and the method you choose is the one at the top. Wilson is the default. Clopper-Pearson never covers less than the stated level, but is wider than needed. Wald, p ± z × √(p(1 − p) / n), is the formula in many textbooks. It is unreliable with fewer than about 10 successes or failures.

## Limits

- Raw data: at most 100,000 values and 2,000,000 characters. n goes up to 1,000,000,000. For long lists, separate values with spaces or commas: browsers become slow with more than about 10,000 lines in a text box.
- Write numbers with a decimal point and without thousands separators. Values like `1,234 2,345` are rejected because the comma is unclear.
- Raw outcomes for a proportion can be 1/0, yes/no, y/n, true/false, success/failure or pass/fail. The first of each pair counts as a success. If the data contains only 0s and 1s, choose whether you want a mean or a proportion.
- Enter a percentage as `52`, not `0.52`. Values between 0 and 1 are rejected as unclear, so for a rate below 1% enter the number of successes. A rounded percentage is used as given, unless no whole count out of n comes near it.
- Confidence levels go from 50% to 99.9999%.
- The formulas assume a simple random sample that is small compared with the population. There is no correction for survey weights, clusters or a small population.
- One group at a time. To compare two means, use a t-test calculator.

## FAQ

<details>
<summary>Should I use t or z for a mean?</summary>

Use t whenever the standard deviation comes from your sample, whatever its size. Fill in `sd` for that. Use z only if the population standard deviation is known from elsewhere. Some textbooks switch to z from n = 30. To reproduce such an answer, enter the standard deviation as `population_sd`.

</details>

<details>
<summary>What does 95% confidence mean?</summary>

If you repeated the study many times and calculated an interval each time, about 95% of those intervals would contain the true value. It does not mean that 95% of the data lies in the interval.

</details>

<details>
<summary>Why is there no single margin of error for a Wilson interval?</summary>

Its limits are not equally far from the sample proportion, except at 50%. Choose Wald if you need one ± figure and have at least about 10 successes and 10 failures.

</details>

<details>
<summary>What if there were no successes at all?</summary>

The interval still works. With 0 failures in 20 tests, the 95% upper bound by the exact method is 13.9%. The Wald formula would give 0% to 0%, which is misleading.

</details>

<details>
<summary>When should I use a one-sided bound?</summary>

When only one direction matters, for example "at least how many customers are satisfied" or "at most how many parts fail". The whole 5% error then goes to that side, so the bound is closer to the estimate than the matching limit of a two-sided interval.

</details>
