## Examples

| You have | Enter | Result |
|---|---|---|
| 88% now, the final counts for 25%, you want 90% | `88`, `25`, `90` | You need at least 96% on the final |
| The same, and the final has 80 points | also `80` as points possible | 76.8 of 80 points, so 77 in whole points |
| 50% now, the final counts for 10%, you want 80% | `50`, `10`, `80` | 350%, so not reachable; the best is 55% |
| 95% now, the final counts for 10%, you want 60% | `95`, `10`, `60` | Already safe: 0% on the final still gives 85.5% |
| 352 of 400 points, and a final of 100 points | `352/400`, `100/500`, `90` | You need at least 98% |

With categories and a target of 85:

```
Homework, 92, 20%
Quizzes, 45/50, 10%
Midterm, 78, 30%
Final, -, 40%
```

The current grade is 84.67%. You can still finish between 50.8% and 90.8%, and you need at least 85.5% on the final.

## How it is calculated

**Needed score = (target − current × (100% − weight of the final)) ÷ weight of the final**

For 88%, 25% and 90%: (90 − 88 × 75%) ÷ 25% = (90 − 66) ÷ 25% = 96%.

With categories, each score is multiplied by its weight:

- **Current grade:** the sum for graded work, divided by the weight of graded work.
- **Worst possible:** the same sum, with 0 for everything not graded yet.
- **Best possible:** the same sum, with full marks for everything not graded yet. Extra credit is not included.
- **Needed:** target minus the sum, divided by the weight that is not graded yet. If several things are open, this is the average you need on them.

The arithmetic is exact. The needed score is rounded up to 2 decimals, so it always reaches the target. Other calculators round to the nearest value and can show 0.01 less.

## What you can enter

- **Grades:** percentages such as `88` or `88%`, or points such as `45/50`. Letter grades do not work, because schools set different percentages for them.
- **Other scales:** set the highest possible grade, for example 4, 10 or 20. The lowest grade is taken as 0, and higher must be better, so the German scale from 1 to 6 does not work. Percentages and points are then converted in proportion.
- **Weight of the final:** `25`, `25%` and `0.25` all mean 25%. In a course counted in points, enter the points of the final and of the whole course, final included: `100/500`.
- **Categories:** one per line, or separated by semicolons. Write `-` for what is not graded yet, and `0` for missing work that counts as zero. `Homework (20%): 92`, columns from a spreadsheet and tables with `|` work too.
- **Both ways at once:** if you fill in a list of categories, the current grade and the weight of the final are ignored, and a note says so.
- **Points instead of weights:** without any weights, scores such as `45/50` count by their points possible. `-/100` is not graded yet.

### If the weights do not add up to 100%

- **Less than 100%:** the rest is treated as not graded yet, and a note says so. Check that you did not forget a category.
- **Off by at most 0.1%,** such as 3 × 33.3%: the weights are scaled to 100%.
- **More than 100%:** an error. For points or credits, enter what the weights of the whole course add up to.

### If something can be read in two ways

- **0.88** is 88% if no grade is above 1, with a note. Next to grades like 90 it is an error. `1` as a weight is an error: write `1%` or `100%`.
- **Small grades:** if no grade is above 20, you are asked for the highest possible grade. With a % sign they are percentages.
- **Weights of 5 or less** may be credits. Write a % sign, or enter what they add up to. Weights such as 0.2 that add up to at most 1 are parts of 1.
- **Score or weight:** the score comes first. If the numbers look swapped, you are asked for a first line such as `Name, Weight, Score`.
- **Exam 1 90** can be exam 1 without a weight, or an exam with the score 1. Use commas: `Exam 1, 90, 30%`.
- **Commas:** `87,5` is read as 87.5, with a note. `1,500` alone is an error. Put a space after each comma between numbers.

## Limits

- At most 200 categories, 20,000 characters, and 9 digits before and after the decimal point.
- A grade above 100% counts as extra credit. More than twice the highest grade is an error.
- Dropped lowest scores, curves and a final that replaces another test are not supported. Leave a dropped score out of the list yourself.

## FAQ

<details>
<summary>What does a needed score above 100% mean?</summary>

Even full marks on the final are not enough for your target, unless there is extra credit. The result shows the best grade you can still get, so you can pick a new target.

</details>

<details>
<summary>What does a needed score of 0% or less mean?</summary>

Your target is already safe. Even with 0% on the final you finish with that grade or a better one.

</details>

<details>
<summary>My school rounds 89.5% up to 90%. What do I enter?</summary>

Enter 89.5 as the grade you want. Rounding rules differ between schools, so the target is compared without any rounding.

</details>

<details>
<summary>Should my current grade include the final?</summary>

No. Enter the grade for the work that is already graded. If your gradebook counts the final as 0 until you take it, the grade shown there is too low. Use the categories instead.

</details>

<details>
<summary>I already took the final. What is my course grade?</summary>

Enter two categories: `Before the final, 88, 75%` and `Final, 96, 25%`. The course grade is 90%.

</details>

<details>
<summary>How do I find out how much the final counts in a points course?</summary>

Divide its points by the points of the whole course, with the final included. A final of 100 points in a course of 500 counts for 20%. You can enter `100/500` directly.

</details>
