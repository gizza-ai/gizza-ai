## Example

In the treated group 20 of 100 people had the event, in the control group 10 of 100. Enter:

```
Treated: 20/100
Control: 10/100
```

| | Result | 95% interval |
|---|---|---|
| Odds ratio | 2.25 | 0.9943 to 5.092 |
| Relative risk | 2 | 0.9866 to 4.054 |
| Risk difference | 0.1, or 10 percentage points | 0.002002 to 0.198 |
| Number needed to harm | 10 | 5.051 to 499.6 |

Fisher's exact test gives p = 0.07343, the chi-square test p = 0.04767, and with Yates's correction p = 0.07471. So one test is below 0.05 and two are not. The calculator shows all of them and says that they disagree. Choose your test before you look at the results, and do not pick the smallest p-value afterwards.

## What the numbers mean

- **Relative risk** (risk ratio) = risk in group 1 ÷ risk in group 2. Here 20% ÷ 10% = 2: the event is twice as common in group 1.
- **Odds ratio** = odds in group 1 ÷ odds in group 2, where odds are events ÷ non-events. Here (20 ÷ 80) ÷ (10 ÷ 90) = 2.25.
- **Risk difference** = risk in group 1 − risk in group 2.
- **Number needed to treat or harm** = 1 ÷ risk difference, without the sign. Here one more event for every 10 people in group 1.

A ratio of 1 and a difference of 0 mean no difference. If you swap the groups, 2 becomes 0.5, so **put the control or reference group second**. The result repeats your table with names: check it first.

## How to enter the table

- **Events of total:** `20/100` or `20 of 100`, one group per line. This is the clearest form.
- **Events and non-events:** `20 80`, also with a comma, tab, semicolon or `|` between. The result says that the numbers were read like this. If the second number is the same in both lines, such as `20 100` and `10 100`, it looks like a total: then there is an error that asks which one you mean.
- **Headings and names** are fine, such as `Group, Died, Survived` or `Group, Relapse, No relapse`. The events must come before the non-events. With the heading `events, total` the second number is the total; `N`, `At risk` and `Number of patients` mean the same. If the headings do not show what the numbers are, there is an error: use `events, no events` or `events, total`.
- **Totals:** a third number that is the sum of the other two, and a third line with the sums, are recognised and not counted.
- **Groups in columns:** choose "Columns" if the first line has the group names, the next one the events and the one after it the non-events. A table with lines such as `Infected` and `Not infected` is of this kind. If the names show that the setting is wrong, there is an error, because the relative risk would be wrong. If they leave it open, there is an error or a note.
- **A name that ends with a number** needs a colon: `Dose 50: 20 80`.
- **Large numbers:** best is `1500`. `1,500` is read as 1500 with a note where that is clear, and otherwise there is an error.

## Limits

- Two groups and two outcomes, whole counts from 0 to 1,000,000,000, at most 2000 characters.
- Counts only. Percentages are refused (except one in brackets that fits its fraction, such as `20/100 (20%)`, which is left out), because 20% of 10 people and 20% of 10,000 people have very different intervals.
- No stratified tables (Mantel-Haenszel), matched pairs (McNemar), logistic regression or exact intervals. For more groups or outcomes use the [chi-square test](/tools/chi-square-test/).
- The people must be independent of each other, and each is counted once.
- This is a calculator for statistics. It does not give medical advice.

## FAQ

<details>
<summary>Should I report the odds ratio or the relative risk?</summary>

If you followed two groups and counted events, as in a trial or a cohort study, the relative risk is easier to understand. In a case-control study you chose how many cases and controls to include, so the risks have no meaning and only the odds ratio can be used. For rare events both are almost the same. For common events the odds ratio is further from 1, so do not read an odds ratio of 2.25 as "2.25 times as likely".

</details>

<details>
<summary>Which methods are used?</summary>

The odds ratio has Woolf's logit interval, the relative risk Katz's log interval, and the risk difference Wald's interval, cut off at −1 and 1. These are the methods in D. Altman's *Practical Statistics for Medical Research*. Fisher's test and both chi-square tests are two-sided. Fisher's p-value adds up all tables that are not more likely than yours, as R and SciPy do.

</details>

<details>
<summary>What happens if a count is zero?</summary>

The odds ratio would be 0 or infinite. Then 0.5 is added to each of the four counts (the Haldane-Anscombe correction), and the result says so. For 5 of 15 against 0 of 15 this gives 16.24. The relative risk gets the same correction only if a group has no events. Such estimates are rough, and their intervals are very wide. The p-values and the risk difference always use your original counts.

If nobody or everybody had the event in both groups, there is no odds ratio at all.

</details>

<details>
<summary>Why is the number needed to treat "not estimable"?</summary>

If the interval of the risk difference includes 0, the data fit both a benefit and a harm. The number needed would then reach from one side through infinity to the other, and a single number would mislead. Report the risk difference with its interval.

</details>

<details>
<summary>Why do the p-values and intervals disagree?</summary>

Each one uses a different approximation. The chi-square test without correction usually gives the smallest p-value, and Yates's correction and Fisher's exact test are more careful. The intervals have their own standard errors. Near the limit they can fall on different sides. If an expected count is below 5, the result has a note, and Fisher's test is the better one.

</details>
