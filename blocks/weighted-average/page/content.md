## Examples

| You have | Enter | Weighted average |
|---|---|---|
| Grades and how much each counts | `90, 20%; 75, 30%; 82, 50%` | 81.5 |
| Grade points and credit hours | `3.0, 4; 4.0, 3; 3.7, 4; 3.3, 3` | 3.4786 |
| Purchases: price and quantity | `$20, 100; $26, 50` | $22 |
| Portfolio: return and allocation | `Stocks, 8%, 60%; Bonds, 3%, 40%` | 6% |
| Loans: rate and balance | `5%, $1000; 7%, $3000` | 6.5% |

Put each item on its own line, or end it with a semicolon.

## How it is calculated

Multiply each value by its weight, add up the results, and divide by the total weight:

**weighted average = (value₁ × weight₁ + value₂ × weight₂ + …) ÷ (weight₁ + weight₂ + …)**

For 90 at 20%, 75 at 30% and 82 at 50%: (18 + 22.5 + 41) ÷ 100% = 81.5.

The result also shows the total weight, the simple average for comparison, and for each item its share of the total weight and how much it adds to the average. The arithmetic is exact, and only the results are rounded.

## What you can enter

- **An item** is an optional label, a value and a weight, separated by commas, tabs or spaces. You can paste columns from a spreadsheet or a Markdown table with `|` borders. A label that contains a comma needs double quotes.
- **The value comes first**, unless you change the order or add a header row such as `Item, Weight, Value`. A header row must name both the value and the weight column. With more than 3 columns it is required.
- **With only spaces** between them, the last two numbers of a line are the value and the weight: `Exam 1 90 30%` has the label "Exam 1". Put a colon after a label that is only a number: `1: 90 30`. Two items on one line need a semicolon between them.
- **Points out of a maximum** are not divided for you. For 18 out of 20 and 45 out of 50, enter the percentages, and the maximum as the weight if every point counts the same: `90%, 20; 90%, 50` gives 90%.
- **Numbers** may have a minus sign, a % sign, a currency sign (`$12.50`), thousands commas (`1,500`) or an exponent (`1e6`).
- **Use one unit per column.** All values need the same unit, and so do all weights: `90%` and `0.9` cannot be mixed.

### If something can be read in two ways

- **Commas:** put a space after a comma that separates two numbers. `90,30` is read as two numbers, `1,500 30` as 1500 and 30, and `90,5 30` as 90.5 and 30, each with a note. `1,500` alone is an error, because it could be one number or two. The comma setting decides such cases. With a decimal comma, a point separates thousands: `1.500` is 1500.
- **Order:** you are asked to set the order if the first numbers add up to exactly 100 or 1, as weights do, and the second ones do not. The same goes for plain numbers followed by amounts of money, such as `100 $12.50`.

## Limits

- Every item needs a weight. None is assumed.
- Weights can be 0 or negative, but their total must be above 0.
- Not accepted: letter grades, fractions and calculations such as `45/50`, numbers in brackets, units such as `3 credits`, rows with totals (a label such as Total or Average), and JSON.
- At most 10,000 items, 500,000 characters, and 30 digits per number. The first 100 items are listed; the average uses all of them.
- Automatic rounding shows up to 4 decimals, or more if a small number needs them to show 4 significant digits. You can set 0 to 15 decimals. Halves round away from zero.

## FAQ

<details>
<summary>Do the weights have to add up to 100%?</summary>

No. The sum is divided by the total weight, so only the proportions matter: weights of 1, 2 and 2 give the same result as 20%, 40% and 40%. If percentages do not add up to 100%, a note says so. During a course that is normal, and the result is your average so far.

</details>

<details>
<summary>What is the difference between a weighted and a simple average?</summary>

A simple average counts every value equally. A weighted average counts some more than others. If 20 students average 80 and 30 students average 90, the simple average of the two is 85, but the average over all 50 students is (20 × 80 + 30 × 90) ÷ 50 = 86.

</details>

<details>
<summary>How do I calculate my average purchase price?</summary>

Use the price as the value and the quantity as the weight. 100 shares at $20 and 50 shares at $26 cost $3,300 in total, so the average is $3,300 ÷ 150 = $22 per share.

</details>

<details>
<summary>Can I enter letter grades?</summary>

No. Enter the grade points of your school's scale instead, for example 3.7 for an A-, with the credit hours as the weight.

</details>

<details>
<summary>Can a weight be negative?</summary>

Yes, for example for a short position in a portfolio. The result can then lie outside the range of the values, and a note says so. The total of all weights must still be above 0.

</details>
