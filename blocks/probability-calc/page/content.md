## What to enter

| Distribution | Parameters | Typical use |
|---|---|---|
| Normal | mean, standard deviation (both empty: 0 and 1) | measurements, test scores, z statistics |
| Binomial | number of trials n, chance of success p | how many of n attempts succeed |
| Poisson | average count λ | how many events happen in a period |
| Student's t | degrees of freedom | t tests, small samples |
| Chi-square | degrees of freedom | goodness of fit, independence, variances |
| F | numerator and denominator degrees of freedom | ANOVA, comparing two variances |

Then choose what to calculate:

- **A probability from a value x:** at most, less than, at least, more than, exactly, between two values, or two-tailed. The result lists the other directions too.
- **A value from a probability:** the quantile (probability below x), the critical value (probability above x), or two critical values with half the probability in each tail.

### Examples

- **At most 3 heads in 10 tosses:** Binomial, n = 10, p = 0.5, x = 3 gives P(X ≤ 3) = **0.171875**. Fewer than 3 heads is P(X < 3) = **0.0546875**.
- **p-value of t = 2.5 with 24 degrees of freedom:** two-tailed **0.019654175**.
- **Critical chi-square at the 5% level, 3 degrees of freedom:** **7.8147279**.

On the command line, give the distribution and then each field by name: `gizza tool probability-calc binomial x=3 n=10 p=0.5`.

## P(X < 3) is not P(X ≤ 3)

Binomial and Poisson variables are counts, so a single value has a probability of its own. "At most 3" includes 3, "less than 3" stops at 2, and "more than 3" starts at 4. The calculator always lists all of them.

For the normal, t, chi-square and F distributions a single value has probability 0, so P(X < x) and P(X ≤ x) are the same. The height of the curve at x is the density. It is not a probability and can be larger than 1.

## Limits

- Write numbers with a decimal point and without thousands separators. `1,500` is rejected because it could be 1500 or 1.5. Only p and the probability can also be percentages or fractions, such as `5%` or `1/20`.
- For p and the probability, `30` without a percent sign is rejected. `1` is read as 100%. The probability for a quantile must be above 0 (from 1e-300) and below 1.
- n is a whole number from 1 to 1,000,000,000. The Poisson mean goes up to 1,000,000,000. Degrees of freedom go from 0.1 to 1,000,000,000 and can have decimals.
- x must be a whole number for binomial and Poisson (up to 1e15 in size); for the others it can be up to 1e100 in size.
- Two-tailed probabilities are for the normal and t distributions only, because the others are not symmetric.
- Probabilities below 1e-300 are shown as "< 1e-300". Quantiles above 1e150, or below 1e-150 for chi-square and F, are not calculated.
- The calculator takes the parameters of a distribution, not raw data. It does not calculate a mean or a test statistic from a sample.

## How it is calculated

Binomial, t and F probabilities come from the regularized incomplete beta function, Poisson and chi-square probabilities from the incomplete gamma function. No normal approximation is used, also not for large n. Both tails are calculated separately, so very small p-values keep their digits. The results were compared with the statistics software R and with the critical values in the [NIST/SEMATECH e-Handbook](https://www.itl.nist.gov/div898/handbook/eda/section3/eda367.htm).

## FAQ

<details>
<summary>Do I enter the standard deviation or the variance?</summary>

The standard deviation. Textbooks often write N(100, 225), where 225 is the variance. Enter its square root, 15.

</details>

<details>
<summary>How do I get a p-value from a test statistic?</summary>

Enter the statistic as x. For a z or t test, choose the two-tailed p-value, or "at least" or "at most" for a one-sided test. For chi-square and F tests, choose "at least", because large values count against the null hypothesis.

</details>

<details>
<summary>Which probability do I enter for a critical value at 95% confidence?</summary>

Enter 0.05, the part outside. For a two-sided test or interval choose "two critical values", which puts 0.025 in each tail: for t with 10 degrees of freedom that gives −2.2281389 and 2.2281389. For a right-tailed test choose "critical value".

</details>

<details>
<summary>Why does the quantile of a binomial distribution not match my probability exactly?</summary>

Counts move in steps, so there is usually no count with exactly 5% above it. The quantile is the smallest count whose cumulative probability reaches the one you entered. The result shows the actual probabilities at that count.

</details>

<details>
<summary>When do I use binomial and when Poisson?</summary>

Use binomial if there is a fixed number of attempts, each with the same chance of success. Use Poisson if you only know an average number of events, such as 4 calls per hour, without a maximum. With a very large n and a very small p both give nearly the same result, with λ = n × p.

</details>
