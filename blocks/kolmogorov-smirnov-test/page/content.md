## Example

Dried weight of ten plants in a control group and ten plants with a treatment (`PlantGrowth` in R):

```
Sample 1: 4.17, 5.58, 5.18, 6.11, 4.5, 4.61, 5.17, 4.53, 5.33, 5.14
Sample 2: 6.31, 5.12, 5.54, 5.5, 5.37, 5.29, 4.92, 6.15, 5.8, 5.26
```

Result: **D = 0.5, p = 0.1678**. D is reached at 5.18: 70% of sample 1, but only 20% of sample 2, is at or below that weight. With alpha = 0.05 this is not significant.

## Which test do you need?

| Question | Compare with | Also enter |
|---|---|---|
| Do two groups have the same distribution? | A second sample | Sample 2 |
| Does the data come from a normal distribution that I know? | Normal, known | Mean and standard deviation |
| Is the data normal at all? | Normal, estimated from the data | Nothing |
| Are these random numbers uniform? | Uniform | Lower and upper end |
| Do these waiting times have a known rate? | Exponential | Rate, or mean = 1 / rate |

## How to read the result

- **D** is the largest vertical distance between two cumulative curves, from 0 to 1. The curve of a sample gives, for each x, the share of its values at or below x.
- **The place of D** is where that distance is first reached. "Just below x" means just before the step of the data at x.
- **The p-value** is the chance of a D this large or larger if the null hypothesis is true. If it is at or below alpha, the result is called significant.
- **Not significant** does not prove that the distributions are the same. With small samples, only large differences show.

## Mean and standard deviation from your own data

The plain one-sample test is only right if you knew the parameters before you saw the data. If you calculate the mean and standard deviation from the same numbers, the curve fits too well and the p-value is too large. Choose "estimated from the data" instead. The tool then runs the **Lilliefors test**, which corrects for this. It needs at least 5 numbers, is two-sided, and its p-value is approximate. For uniform and exponential distributions there is no such correction here.

## One-sided tests

"Greater" can mean larger values or a higher curve, which are opposites. This tool names the values:

| Look for | Curve of the data | SciPy and R |
|---|---|---|
| Smaller values in the data | Above the other | `greater` |
| Larger values in the data | Below the other | `less` |

## Exact and asymptotic p-values

- **Exact** is the default for all sizes that fit here. It follows SciPy's `ks_2samp` and `kstest`. R switches to an approximation for larger samples unless you set `exact = TRUE`.
- **Asymptotic** is the formula for large samples, as in SciPy's `method='asymp'`. It can be far off for small samples. For the two samples above it gives 0.112 instead of 0.1678, and the simpler limit in R gives 0.1641.
- **Ties** are values that occur more than once. The test assumes that there are none, so its p-value is only approximate then. For two samples, the exact method also shows the exact p-value that counts the ties, as R does.

## What you can enter

- **Raw numbers**, separated by spaces, commas, semicolons, tabs or new lines. Not counts, frequency tables or summary statistics.
- **Use a decimal point**, and no thousands separators. `1,2,3` is three numbers, but `1,500` or `2,5` in a list is an error until you choose what the comma means. A comma followed by a space always separates numbers.
- **Notes** in the result say if something else was unclear, such as `1.500` or several numbers on every line.
- A heading without digits on the first line is skipped. Missing values, percent signs and units are errors.

## Limits

- 2 to 10,000 numbers and at most 200,000 characters per sample. The largest samples take a few seconds.
- Alpha from 0.0001 to 0.5.
- The two samples must be independent. Two measurements of the same people are not.
- Only continuous distributions: normal, uniform and exponential (starting at 0).

## FAQ

<details>
<summary>What is the difference between a KS test and a t-test?</summary>

A t-test compares means. The Kolmogorov-Smirnov test compares whole distributions, so it can also find a difference in spread or shape. If only the mean matters to you, a t-test usually finds a difference with less data.

</details>

<details>
<summary>Why does R show a different p-value?</summary>

R uses an approximation if the product of the two sample sizes is 10,000 or more, or if one sample has 100 values or more, or has ties. Add `exact = TRUE` in R to compare. With ties in two samples, R's exact p-value is the one that this tool shows as "Counted with the ties".

</details>

<details>
<summary>Can two samples have different sizes?</summary>

Yes. The exact p-value takes both sizes into account.

</details>

<details>
<summary>Why can my result never be significant?</summary>

With very small samples even a complete separation is not rare enough. With 3 and 3 values, the smallest possible two-sided p-value is 0.1. A note tells you when this is the case.

</details>

<details>
<summary>Is this a good normality test?</summary>

It is a common one, but the Shapiro-Wilk test finds more departures from normality with the same data. With thousands of values, any of these tests will also report differences that are too small to matter, so look at a plot too.

</details>
