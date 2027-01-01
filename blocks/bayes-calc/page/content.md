## Example

A disease affects 1% of the people tested. The test finds 80% of those who have it, and is wrongly positive for 9.6% of those who do not. Someone tests positive. How probable is it that they have the disease?

- **Input:** prior `1%`, sensitivity `80%`, false positive rate `9.6%`
- **After a positive test:** 7.764%, about 1 in 13
- **After a negative test:** 0.223%, about 1 in 448

Many people guess 70% to 80%. The tree shows why that is wrong:

```text
10,000 people
├─ 100 have the condition (1%)
│  ├─ 80 test positive (80%)
│  └─ 20 test negative (20%)
└─ 9,900 do not (99%)
   ├─ 950 test positive (9.6%)
   └─ 8,950 test negative (90.4%)
```

Of the 1,030 people who test positive, only 80 have the disease. The rest are false alarms from the much larger healthy group.

## Three ways to use it

- **A test:** the prior, the sensitivity, and the specificity or the false positive rate. You get the probability after a positive and after a negative result, both likelihood ratios and the tree.
- **A likelihood ratio:** the prior and one or more ratios. A prior of 40% and a ratio of 2 give 57.14%.
- **Several hypotheses:** a list with a prior and a likelihood for each. Three machines make 20%, 30% and 50% of all parts, and 5%, 3% and 1% of their parts are defective. A defective part comes from machine C with a probability of 20.83%.

## What the inputs mean

| Input | Meaning | Also called |
|---|---|---|
| Prior | Probability before the evidence | Prevalence, base rate, pre-test probability |
| Sensitivity | Share of people **with** the condition who test positive | True positive rate, 100% − false negative rate |
| Specificity | Share of people **without** the condition who test negative | True negative rate |
| False positive rate | Share of people **without** the condition who test positive | 100% − specificity |
| Likelihood ratio | How many times more probable the evidence is if the hypothesis is true than if it is false | Bayes factor |
| Likelihood | Probability of the evidence if one hypothesis is true | |

Specificity and false positive rate are easy to swap. Enter one of them; the result shows both. If you enter both, they must add up to 100%. If the values look swapped, a note says so.

## How to write a probability

- `5%`, `0.05`, `1 in 20`, `1/20` and `50 per 1,000` all mean 5%.
- The prior can also be odds: `odds 1:4` or `4:1 against`, both 20%.
- **A number without a percent sign must be below 1.** `80` is refused, because it is not clear whether the sign is missing. `1` is refused too: it can mean 1% or 100%. In a list, `1` is read as 100%, with a note, if another value of the same column is a plain number between 0 and 1.
- Also refused, because they can mean two things: `1:4` without the word odds, `1,234%`, `1 in 1.000`, and a list where only some values of a column have a percent sign. Ranges and `<1%` are refused as well.
- `2,5%` is read as 2.5%, with a note.

## How it is calculated

- **After a positive test:** prior × sensitivity ÷ (prior × sensitivity + (1 − prior) × false positive rate)
- **After a negative test:** prior × (1 − sensitivity) ÷ (prior × (1 − sensitivity) + (1 − prior) × specificity)
- **With a likelihood ratio:** odds after = odds before × likelihood ratio, where odds = p ÷ (1 − p)
- **Several hypotheses:** prior × likelihood of each, divided by the sum over all of them

## Limits

- **Repeated tests are assumed to be independent.** The same test often makes the same error again, for example because of another illness, and then the real probability is less extreme. The same goes for several likelihood ratios. You can enter up to 20 results or ratios.
- **Hypotheses must exclude each other and cover every case.** Their priors must add up to 100%, or you get an error. Tick the box to scale them; a note then says so. Rounding of up to 0.1 percentage points, such as 3 × 33.3%, is always scaled, with a note. Likelihoods need not add up to 100%.
- A list can have 2 to 50 hypotheses with different names of up to 60 characters, and 10,000 characters in all. With decimal commas, separate the parts with semicolons.
- A probability is 0%, 100%, or from 0.0000001% to 99.9999999%. Likelihoods in a list can be as small as 1e-100. A likelihood ratio is 0, or from 0.000000001 to 1,000,000,000.
- The likelihood ratio field takes up to 500 characters, each other single field up to 100. `none` counts as empty.
- The tree has 10,000 people, or more if a group would have fewer than 5. Groups are rounded to whole people; the percentages are calculated from the exact values. Groups that are too small even for 1,000,000,000,000 people are shown as 0, with a note.
- This is arithmetic, not medical advice. The result is only as good as the prior, and a person with symptoms has a higher prior than the general population.

## FAQ

<details>
<summary>Why is the result so low when the test is 99% accurate?</summary>

Because the condition is rare. If 0.3% of people use a drug and a test has 99% sensitivity and 99% specificity, 30 of 10,000 are users and about 30 of them test positive. But 1% of the 9,970 others, about 100 people, test positive too. So only 23% of the positive tests are right. Ignoring this is called the base rate fallacy.

</details>

<details>
<summary>Is the posterior the same as the positive predictive value?</summary>

Yes. The probability after a positive test is the positive predictive value (PPV). The probability after a negative test is 100% minus the negative predictive value (NPV), because it is the chance of having the condition in spite of the result.

</details>

<details>
<summary>What does a second positive test change?</summary>

The result of the first test becomes the prior of the second. In the example above, two positive tests give 41.23% and not 7.764%. That is only right if the two errors are independent. A different kind of test comes closer to that than the same test again; for that, enter the likelihood ratios of both.

</details>

<details>
<summary>How do I get the likelihood ratio of a test?</summary>

For a positive result, divide the sensitivity by the false positive rate: 0.8/0.096 = 8.333. For a negative result, divide 1 − sensitivity by the specificity: 0.2/0.904 = 0.2212. You can enter the division as it is, `0.8/0.096`. If you enter a test, the result shows both ratios.

</details>

<details>
<summary>What do I enter if I do not know the prior?</summary>

There is no neutral value. 50% is an assumption too, and usually far too high for a rare condition. Try a low and a high value and see how much the result changes, or look at the likelihood ratio, which does not depend on the prior.

</details>
