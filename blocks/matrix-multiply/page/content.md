## How to enter a matrix

| Way | Write |
|---|---|
| One row per line | `1 2` on the first line, `3 4` on the second |
| On one line | `1 2; 3 4` or `[1, 2; 3, 4]` |
| Column vector | `5; 6`, or one number per line |
| Nested list | `[[1, 2], [3, 4]]` or `np.array([[1, 2], [3, 4]])` |
| From a spreadsheet | copy the cells and paste them |
| LaTeX | `\begin{bmatrix} 1 & 2 \\ 3 & 4 \end{bmatrix}` |

Separate the entries of a row with spaces, commas or tabs. Entries can be numbers such as `-6`, `0.25`, `1/3` or `2e-5`. The end of the result shows how your matrices were read.

### Examples

- `1 2; 3 4` times `5 6; 7 8` is **19 22; 43 50**. In the other order, the product is 23 34; 31 46.
- `1 2 3; 4 5 6` times `7 8; 9 10; 11 12` is **58 64; 139 154**.
- `1 1; 1 0` with an empty B and the power 10 is **89 55; 55 34**. These are Fibonacci numbers.

## When do two matrices fit?

A needs as many columns as B has rows. An m × n matrix times an n × p matrix gives an m × p matrix. The first number is always the number of rows.

Each entry of the product is a row of A times a column of B. Multiply the first numbers, the second numbers and so on, then add the results. For the first entry of `1 2; 3 4` times `5 6; 7 8`, that is 1 × 5 + 2 × 7 = 19.

If the sizes do not fit, the message names both of them and says what would fit.

## Limits

- Up to 50 × 50 and 20,000 characters per matrix. Steps are shown if A, B and the product have at most 5 rows and 5 columns, and for a power only if it is 2.
- Each number can have 30 significant digits and, unless it is 0, a size from 1e-50 to below 1e50.
- Write decimals with a point and no thousands separators. A comma always separates entries, so `1,500; 2,300` is a 2 × 2 matrix.
- A space also separates entries. Write the mixed number 1 1/2 as `3/2`, and 1-2 as `-1`.
- Complex numbers, symbols and functions such as `sqrt(2)` are not supported.
- Decimals have 2 to 15 significant digits. Whole numbers up to 15 digits are not rounded. Exact fractions are left out if an entry is longer than 60 characters.
- Powers go from 0 to 1000 and need a square matrix. High powers of large matrices, or of entries with many digits, are rejected if they take too long.
- Results with entries beyond 1e300 or below 1e-300 in size are rejected.

## FAQ

<details>
<summary>Is A × B the same as B × A?</summary>

Usually not. The two products can have different sizes, and often only one of them exists. Even for square matrices the entries usually differ, so check the order before you start.

</details>

<details>
<summary>How do I multiply a matrix by a vector?</summary>

Enter the vector as a column in B, with one number per line or as `5; 6`. A vector typed as `5 6` is one row. It is not turned into a column for you, but you can select "B: A × Bᵀ" to do that.

</details>

<details>
<summary>How do I get a dot product?</summary>

Enter one vector as a row in A and the other one as a column in B. For two rows, select "B: A × Bᵀ". The result has one entry. `1 2 3` and `4 5 6` give 32.

</details>

<details>
<summary>Does this multiply entry by entry?</summary>

No. It calculates the matrix product, rows times columns. This is `A @ B` in NumPy and `A * B` in MATLAB. In NumPy, `A * B` multiplies entry by entry, which gives other numbers.

</details>

<details>
<summary>How do I multiply every entry by the same number?</summary>

Use a square matrix with that number on the diagonal and zeros elsewhere. To triple a matrix with two columns, multiply it by `3 0; 0 3`.

</details>

<details>
<summary>Can I only transpose a matrix?</summary>

Yes. Leave B empty, set the power to 1 and select "A: Aᵀ × B".

</details>

<details>
<summary>Why do other programs show 0.30000000000000004?</summary>

They calculate with rounded binary numbers. This tool keeps every entry as an exact fraction, so 0.1 + 0.2 is exactly 0.3. Only the decimal form of the result is rounded, and the result says so when that happens.

</details>
