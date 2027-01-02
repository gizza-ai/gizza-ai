## Example

Two independent groups, five and four people, and their age when an illness was found:

```
Sample 1: 19, 22, 16, 29, 24
Sample 2: 20, 11, 17, 12
```

Result: **U = 17 for sample 1, U = 3 for sample 2, p = 0.1111** (exact, two-sided). The people in sample 1 are older in 17 of the 20 possible pairs, but with so few people that can still be chance: at alpha = 0.05 it is not significant.

## How to read the result

- **U** counts pairs. Compare every value of one sample with every value of the other: U of a sample is the number of pairs in which it has the larger value. Ties count half. Both values of U add up to n1 × n2.
- **The p-value** is the chance of a U at least this extreme if both samples come from the same distribution. At or below alpha, the result is called significant.
- **Rank-biserial r** is the effect size: (U1 − U2) ÷ (n1 × n2), from −1 to 1. It is above 0 if sample 1 tends to have the larger values. The same number comes from 1 − 2 × U2 ÷ (n1 × n2).
- **z** belongs to the normal approximation. It is shown next to an exact p-value too, because reports often ask for it.
- **Not significant** does not prove that the samples are the same.

## Which U is the right one?

| Source | U |
|---|---|
| SciPy (`mannwhitneyu`) | U of the first sample |
| R (`wilcox.test`) | U of the first sample, called W |
| Tables in textbooks | The smaller of the two |

The result shows all of them with a label. The two-sided p-value does not depend on this choice.

## Exact or asymptotic?

- **Automatic** follows SciPy: exact if there are no ties and at least one sample has 8 values or fewer, otherwise the normal approximation with tie correction and a continuity correction of 0.5.
- **Exact** is possible if one sample has at most 100 values and n1 × n2 is at most 40,000, also with ties. Ties are then counted, as in R 4.6, and a two-sided p-value is twice the smaller tail. SciPy's `method='exact'` ignores ties, so it can give another number.
- **Asymptotic** is always the normal approximation. You can switch off the continuity correction to compare with a calculation by hand.

## What you can enter

Put each sample in its own field, or both in the first field in one of these forms:

| Form | Example |
|---|---|
| One sample per line, with or without names | `Control: 5.1, 6.2, 4.8` and below it `Treated: 7.3, 6.9` |
| Two columns, pasted from a spreadsheet, with or without headings | `5.1;6.2` on each line |
| A group and a value on each line | `A,5.1` |

- The sample that comes first is sample 1. If both are in the first field, leave the second one empty.
- Columns can have different lengths. An empty cell is left out; it is not a zero.
- Write a decimal point. Decimal commas are read if semicolons or tabs separate the cells. If a comma could mean two things, you get an error that says what to choose.
- Thousands separators, percent signs, units and words for missing values such as NA are errors.

## Limits

- 2 to 5,000 numbers per sample and at most 200,000 characters per field.
- Alpha from 0.0001 to 0.5.
- Ranks are listed for up to 50 values in total.
- Exactly two independent samples. There is no signed-rank test, no Kruskal-Wallis test and no confidence interval here.

## FAQ

<details>
<summary>Is this the same as the Wilcoxon rank-sum test?</summary>

Yes. The rank sum and U differ only by a fixed number, n1 × (n1 + 1) ÷ 2, so the p-value is the same. The Wilcoxon signed-rank test is a different test.

</details>

<details>
<summary>My data are measured before and after. Can I use this test?</summary>

Not if the same people or things were measured twice. Those values belong together in pairs, and the Wilcoxon signed-rank test uses that: `scipy.stats.wilcoxon` in Python, or `wilcox.test` with `paired = TRUE` in R. This tool assumes that all values are independent.

</details>

<details>
<summary>Why does R show a different p-value?</summary>

R calculates the exact p-value if both samples have fewer than 50 values, and R 4.6 does so with ties as well. Set the p-value to "Exact" to get the same number. SciPy already uses the approximation if both samples have more than 8 values.

</details>

<details>
<summary>Does the test compare medians?</summary>

Only if both distributions have the same shape and spread. In general it tests if one sample tends to have larger values. Two samples can have equal medians and still give a small p-value.

</details>

<details>
<summary>Why can my result never be significant?</summary>

With very small samples, even a complete separation is not rare enough. With 3 and 3 values, the smallest possible two-sided p-value is 0.1. A note tells you when this is the case.

</details>

<details>
<summary>What if I have three or more groups?</summary>

Use the Kruskal-Wallis test for all groups together. Many Mann-Whitney tests in a row find differences by chance, unless the p-values are corrected for that.

</details>
