## Example

Eight students studied 1, 2, 3, 4, 5, 6, 7 and 8 hours. Their exam scores are 52, 50, 61, 58, 70, 74, 69 and 81.

- **Pearson's r = 0.932439**, p = 0.000732425, 95% interval 0.664165 to 0.987959
- **Spearman's rho = 0.880952**, exact p = 0.00724206
- **Kendall's tau-b = 0.714286**, exact p = 0.0141369

Students who studied longer had higher scores, and the points are close to a rising line. A p below 0.05 means that a correlation this strong would be rare if the two had nothing to do with each other. It does not prove that studying caused the scores.

## Which coefficient should I use?

| | Measures | Good for |
|---|---|---|
| Pearson's r | how close the points are to a straight line | measured values without strong outliers |
| Spearman's rho | whether y steadily rises or falls with x, from the ranks | curves that only go up or only go down, outliers, ratings |
| Kendall's tau-b | how many more pairs of points agree in direction than disagree | small samples and many equal values |

All three go from −1 to 1, and 0 means no relation of that kind. Kendall's tau is usually smaller than the other two for the same data, so do not compare them with each other.

## How to paste your data

- **Two columns:** copy them from a spreadsheet, or write one pair per line with a comma, semicolon, tab or space between x and y. Two rows, first x and then y, work too.
- **Two lists:** put x and y in their own fields, in the same order and with the same number of values. Lists of unequal length are an error.
- **A name in front of a list**, such as `Height 2020: 150, 160`, and a remark such as ` # second run` at the end of a line are taken off. Other words or a unit only at the first or last of several values on a line (`about 1, 2, 3` or `1, 2, 3 cm`) are an error, so that no value gets lost.
- **Headings** are left out and used as names in the plot. A heading of plain numbers, such as 2019 and 2020, looks like data, so delete it.
- **Missing values:** a row with an empty cell, `NA` or something that is not a number is left out as a pair. The notes count and list these rows. If more than half of the rows have unreadable cells, there is an error.
- **Decimal commas:** put a semicolon or tab between the columns, such as `1,5; 2,5`. Alone on a line, `1,5` is the pair x = 1, y = 5.
- **Thousands:** best is to write `1500`. A cell with `1,500` is 1500 or 1.5, whichever the other numbers show, and a note says how it was read. Next to whole numbers from 100 up, such as `900`, it is 1500. If it is still not clear and would change the result, there is an error.
- **Units** such as `5 kg` are fine if the same one is at every value of the column.

## Limits

- 3 to 20,000 pairs, and at most 1,000,000 characters. The interval needs 4 pairs.
- Numbers from 1e-100 to 1e100.
- Two columns only. For many columns use the [covariance and correlation matrix](/tools/covariance-matrix-builder/). For the equation of the line use [least-squares regression](/tools/least-squares-regression/).
- All p-values are two-sided. The interval is for Pearson's r only.
- The p-value and the interval of r assume pairs that are independent of each other, and values that are roughly normal.

## FAQ

<details>
<summary>How are the p-values calculated?</summary>

- **Pearson:** Student's t with n − 2 degrees of freedom.
- **Spearman:** the same t formula with the ranks. This is an approximation and rough below 10 pairs, so up to 9 pairs there is also an exact p. It comes from trying all orders of the ranks.
- **Kendall:** exact without equal values up to 33 pairs, and also for more pairs if at most one pair of points is out of order. Otherwise a normal approximation, with a correction for equal values.

The result names the method behind Spearman's and Kendall's p. Except for the additional exact p of Spearman, these are the methods of SciPy.

</details>

<details>
<summary>What does the note about one point mean?</summary>

One outlier can create a correlation or hide it. The calculator leaves out each point once and looks for the one that changes r most. If r moves by more than 0.1, the note shows r without that point, and the plot has a ring around it. Check if the point is a typing error. If it is a real value, report both results, or use Spearman or Kendall. With few pairs this note is common, because then each point counts a lot.

</details>

<details>
<summary>Why is r near 0 although the plot shows a clear pattern?</summary>

r measures only a straight-line relation. For y = x² from −3 to 3, y is fully decided by x, but r is 0, because the left half falls and the right half rises. Spearman and Kendall do not see such a curve either. Always look at the plot.

</details>

<details>
<summary>Why is there an error for a column with equal values?</summary>

If x or y never changes, there is no relation to measure, and the formula divides by zero. Such a result is undefined. It is not 0.

</details>

<details>
<summary>What do r² and the confidence interval tell me?</summary>

r² is the part of the variation in y that a straight line through the points explains: r = 0.9 gives 0.81, so 81%. The interval shows how precisely the sample fixes the correlation. With few pairs it is wide, even if r is high. It is calculated with Fisher's z, and you can choose the level, such as 90 or 99 percent.

</details>

<details>
<summary>How are equal values (ties) handled?</summary>

For Spearman they get the average of their ranks. For Kendall the calculator uses tau-b, which corrects for ties in both columns. With ties there is no exact p for Kendall.

</details>
