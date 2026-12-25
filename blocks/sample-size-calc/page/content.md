## Examples

- **Survey:** for a margin of error of ±5% at 95% confidence you need **385** completed responses. If the whole group is only 20,000 people, **377** are enough. If 25% of people respond, invite **1,508**.
- **Margin of error:** with 1,000 completed responses, a survey result is within **±3.1 percentage points** at 95% confidence.
- **A/B test:** to see whether a page converts 12% instead of 10%, you need **3,841 people per group**, 7,682 in total, at 95% confidence and 80% power.

Completed responses for a survey of a very large group, with an expected percentage of 50%:

| Margin of error | 90% confidence | 95% confidence | 99% confidence |
|---|---|---|---|
| ±1% | 6,764 | 9,604 | 16,588 |
| ±2% | 1,691 | 2,401 | 4,147 |
| ±3% | 752 | 1,068 | 1,844 |
| ±4% | 423 | 601 | 1,037 |
| ±5% | 271 | 385 | 664 |
| ±10% | 68 | 97 | 166 |

## What to fill in

| You plan | Fill in | To get the reverse |
|---|---|---|
| A survey of a percentage, such as "how many people like it" | Margin of error | The number of people you have gives the margin of error |
| A survey of an average, such as "how much people spend" | Standard deviation and margin of error | The same |
| An A/B test of two percentages, such as conversion rates | Current percentage and smallest difference | The number of people per group gives the smallest difference you can detect |
| An A/B test of two averages | Standard deviation and smallest difference | The same |

### Input that can be read in two ways

- **A difference of `20%`** on a current 10% could mean 10% to 30% or 10% to 12%. Write `20 points` or `20% relative`, or choose one in the list. It is only read without that if just one of the two is possible, and a note says so.
- **A difference without a sign** is a rise. For a drop, write `-2 points`. The two need different numbers of people, so for `2 points` the result shows both.
- **`0.05`** as a margin of error could be 5% or 0.05%, so it is refused. Write `5%`. The same goes for the other percentages below 1 without a percent sign, and for a response rate of `1`.
- **Confidence level:** `0.95` is read as 95%. A significance level of 5% is a confidence level of 95%.
- **`1,500`** people is read as 1500, with a note. `1.500` people is refused. For a standard deviation, `1.500` is read as 1.5, with a note. `5m` people is 5 million.
- **No margin of error** and no number of people: a survey of a percentage then uses 5%, and a note says so.
- **Number of people you have:** for an A/B test this is per group, not the total.

## How it is calculated

- **Survey of a percentage:** n = z² × p × (1 − p) ÷ E², where E is the margin of error and p the expected percentage. For 95% confidence, z is 1.96.
- **Survey of an average:** n = (z × s ÷ E)², where s is the standard deviation.
- **Small population of N people:** n ÷ (1 + (n − 1) ÷ N), called the finite population correction.
- **A/B test of two percentages:** (z₁ × √(2 × m × (1 − m)) + z₂ × √(p₁(1 − p₁) + p₂(1 − p₂)))² ÷ (p₂ − p₁)² per group. Here m is the average of p₁ and p₂, z₁ belongs to the confidence level and z₂ to the power.
- **A/B test of two averages:** the exact power of the t-test, with the same standard deviation in both groups.

The number of people is always rounded up.

## Limits

- The formulas assume that people are picked at random. More people do not repair a sample that is not random, such as an open web poll.
- Not included: clusters, weights, groups of different sizes, more than two groups, and a continuity correction.
- For percentages, the formulas need at least about 10 answers of the rarer kind. A note warns you if you can expect fewer.
- For a survey of an average with fewer than 30 people, the real margin of error is somewhat larger, and a note says so.
- Margin of error: 0.01% to 50%. Expected percentage: 0.0001% to 99.9999%. Response rate: 0.1% to 100%. Confidence and power: 50% to 99.9999%, and power must be higher than the significance level.
- People: whole numbers up to 10^12, and at least 2 per group. Standard deviations, and margins and differences of averages: from 0.000000001 to 10^12, without a unit.
- Each field takes one number of at most 100 characters, without ranges or exponents. A decimal comma works: `2,5%`. `none` counts as empty.

## FAQ

<details>
<summary>What should I enter as the expected percentage?</summary>

For a survey, leave it empty if you do not know. The calculation then uses 50%, which needs the most people, so your sample is large enough whatever the answer is. If an earlier survey found about 20%, enter that: ±5% then needs 246 people instead of 385. For an A/B test, enter the percentage you have now.

</details>

<details>
<summary>Why does this say 385 when another calculator says 384?</summary>

The formula gives 384.1. Rounded up, that is 385, so that the margin of error is not above 5%. Others round to the nearest whole number. For a population of a million, the correction gives 384.0 and the answer is 384.

</details>

<details>
<summary>Does a larger population need a larger sample?</summary>

Hardly, once it is large. A margin of ±5% needs 278 people out of 1,000, 370 out of 10,000 and 384 out of a million. That is why you can leave the population empty.

</details>

<details>
<summary>What is the smallest difference to detect?</summary>

The smallest change that would matter to you, also called the minimum detectable effect. Do not enter the change you hope for: if the real change is smaller, the test will probably miss it. Half the difference needs about four times as many people.

</details>

<details>
<summary>What is power?</summary>

The chance that the test finds the difference if it is really there. 80% is usual, so one real difference in five is missed. With 90% power, the example from 10% to 12% needs 5,142 people per group instead of 3,841.

</details>

<details>
<summary>May I stop an A/B test as soon as the result is significant?</summary>

No. If you look again and again and stop at the first significant result, you find differences that are not there much more often than the 5% you planned. Decide the number of people first, and look at the result when you have them.

</details>
