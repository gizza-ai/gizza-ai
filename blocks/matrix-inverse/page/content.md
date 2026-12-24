## How to enter the matrix

| Way | Write |
|---|---|
| One row per line | `4 7` on the first line, `2 6` on the second |
| On one line | `4 7; 2 6` or `[4, 7; 2, 6]` |
| Nested list | `[[4, 7], [2, 6]]` or `np.array([[4, 7], [2, 6]])` |
| From a spreadsheet | copy the cells and paste them |
| LaTeX | `\begin{bmatrix} 4 & 7 \\ 2 & 6 \end{bmatrix}` |

Separate the entries of a row with spaces, commas or tabs. Entries can be numbers such as `-6`, `0.25`, `1/3` or `2e-5`. The end of the result shows how your matrix was read.

### Examples

- `4 7; 2 6` has the determinant 10 and the inverse **3/5, -7/10; -1/5, 2/5**, which is 0.6, -0.7; -0.2, 0.4.
- `1 2 3; 4 5 6; 7 8 9` is **singular**, because row 3 = -row 1 + 2 × row 2.

## How it works

All entries are kept as exact fractions. Gauss-Jordan elimination turns [A | I] into [I | A⁻¹]. Nothing is rounded on the way, so a zero pivot really is zero. That makes the answer "singular" certain. Only the decimal form of the result is rounded.

If the matrix is singular, you see which row is a combination of the others.

## Limits

- Up to 30 × 30 and 20,000 characters. Steps are shown up to 5 × 5.
- Each number can have 30 significant digits and, unless it is 0, a size from 1e-50 to below 1e50.
- Write decimals with a point and no thousands separators. A comma always separates entries, so `1,500; 2,300` is a 2 × 2 matrix.
- A space also separates entries. Write the mixed number 1 1/2 as `3/2`, and 1-2 as `-1`.
- Complex numbers, symbols and functions such as `sqrt(2)` are not supported.
- Decimals have 2 to 15 significant digits. Whole numbers up to 15 digits are not rounded. Exact fractions are left out if an entry is longer than 40 characters. A determinant longer than that is rounded.
- Large matrices whose entries have very many different denominators are rejected.
- There is no pseudoinverse and no inverse modulo a number.

## FAQ

<details>
<summary>When does a matrix have no inverse?</summary>

If it is not square, or if its determinant is 0. A square matrix with determinant 0 is called singular. One of its rows is then a combination of the other rows, or contains only zeros.

</details>

<details>
<summary>Why does other software give an inverse for a singular matrix?</summary>

Most software calculates with rounded binary numbers. The determinant of `2 4 6; 2 0 2; 6 8 14` is exactly 0, but rounding can turn it into a tiny number. The result is then an "inverse" with entries near 10¹⁵. This tool calculates with fractions and reports the matrix as singular.

</details>

<details>
<summary>What does the condition number tell me?</summary>

It shows how much errors in the entries can grow in the inverse. With a condition number of 1,000, you can lose about three digits. It is at least 1. This tool uses the 1-norm: the largest column sum of absolute values of A, times that of A⁻¹.

</details>

<details>
<summary>Why is my inverse full of huge numbers?</summary>

The matrix is close to a singular one. Rounded entries are a common cause. `1 1/3; 3 1` is singular, but `1 0.333; 3 1` has an inverse with entries up to 3,000. Enter fractions instead of rounded decimals.

</details>

<details>
<summary>How can I check the result?</summary>

Multiply the matrix by its inverse. The product is the identity matrix, with ones on the diagonal and zeros elsewhere. With rounded decimals, the product is only close to it. Use the exact fractions for an exact check.

</details>

<details>
<summary>Should I use the inverse to solve Ax = b?</summary>

By hand or for a small matrix, x = A⁻¹b is fine. In numerical software, solve the system directly. That is faster and usually more accurate.

</details>
