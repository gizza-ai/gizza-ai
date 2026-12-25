## How to enter a system

| Way | Write |
|---|---|
| Equations | `2x + 3y = 8` on the first line, `x - y = 1` on the second |
| On one line | `2x + 3y = 8; x - y = 1` |
| Augmented matrix | `2 3 \| 8` on the first line, `1 -1 \| 1` on the second |
| Matrix A and vector b | `2 3; 1 -1` in the first field, `8; 1` in the field for b |
| Nested list | `[[2, 3], [1, -1]]` and `[8, 1]`, also with `np.array(...)` |
| LaTeX | `\begin{cases} 2x + 3y = 8 \\ x - y = 1 \end{cases}`, or `bmatrix` and `array` |

Unknowns can stand on both sides, and round brackets work: `2(x + y) = 8 - y`. The end of the result shows how your system was read. Check it if the answer surprises you.

### Examples

- `2x + 3y = 8; x - y = 1` has one solution: **x = 11/5 = 2.2** and **y = 6/5 = 1.2**.
- `x + 3y - 2z = 5; 3x + 5y + 6z = 7` has infinitely many: **x = -1 - 7 × z** and **y = 2 + 3 × z**, where z can be any number.
- `3x - 4y = 1; 3x - 4y = 2` has **no solution**, because equation 1 - equation 2 gives 0 = -1.

## How your input is read

- Name each unknown with one letter and an optional index: `x`, `y`, `x1`, `x_2`. `xy` is an error, because it could be a product.
- `x2` is an unknown of its own, not x squared. `1/2x` means (1/2)x.
- Write the factor before the unknown: `2x`, `(2)x` or `2*x`.
- Equations can be numbered as `1)` or `1.`, but not as `(1)`, because a number in brackets is a factor. If all equations start with numbers such as `(1)` and a space, you get an error that says what to change.
- Write decimals with a point and no thousands separators. In a matrix a comma always separates numbers, so `1,500` is two of them. In equations it is an error.
- Write the mixed number 1 1/2 as `3/2`.
- `2e-5` is the number 0.00002. If you also use an unknown called e, you get an error that says what to change.
- For a matrix, the unknowns are called x1, x2 and so on. Without a bar and without b, the last column is taken as b only if there is one more column than rows.

## Limits

- Up to 30 equations and 30 unknowns, and 20,000 characters per field. Steps are shown up to 5 equations and 5 unknowns.
- Each number can have 30 significant digits and, unless it is 0, a size from 1e-50 to below 1e50.
- Powers, products of unknowns, inequalities, complex numbers, functions such as `sqrt(2)` and constants such as π are not supported.
- Decimals have 2 to 15 significant digits. Whole numbers up to 15 digits are not rounded. Exact fractions are left out if one is longer than 40 characters.
- Large systems whose numbers have very many different denominators or powers of ten are rejected, and so are equations with very long products.
- There is one right-hand side at a time, and no least-squares approximation for systems without a solution.

## FAQ

<details>
<summary>How does the solver work?</summary>

It uses Gauss-Jordan elimination on the augmented matrix [A | b]. All numbers are kept as exact fractions, so nothing is rounded on the way. Only the decimal form of the result is rounded.

</details>

<details>
<summary>When does a system have no solution or infinitely many?</summary>

It has no solution if some combination of the equations gives a false statement, such as 0 = 1. It has infinitely many if the equations agree but leave at least one unknown free. In terms of rank: there is no solution if [A | b] has a higher rank than A, and there are infinitely many if both ranks are equal but lower than the number of unknowns.

</details>

<details>
<summary>Can I have more equations than unknowns, or fewer?</summary>

Yes. With more equations there is a solution only if all of them agree. With fewer equations there is never exactly one solution: there are either infinitely many or none.

</details>

<details>
<summary>Why do my rounded measurements give no solution?</summary>

The numbers are used exactly as typed. If you have more equations than unknowns, rounded values almost never agree exactly. A least-squares fit gives the closest answer in that case, but this tool does not calculate one.

</details>

<details>
<summary>What does the condition number tell me?</summary>

It shows how much errors in your numbers can grow in the solution. With a condition number of 1,000, you can lose about three digits. If it is high, enter fractions such as `1/3` instead of 0.333. It is shown if there are as many equations as unknowns and exactly one solution.

</details>

<details>
<summary>How can I check the result?</summary>

Put the values into every original equation. Both sides must be equal. Use the exact fractions, because with rounded decimals the two sides are only close.

</details>
