## How to enter the matrix

| Way | Write |
|---|---|
| One row per line | `4 1` on the first line, `6 3` on the second |
| On one line | `4 1; 6 3` or `[4, 1; 6, 3]` |
| Nested list | `[[4, 1], [6, 3]]` or `np.array([[4, 1], [6, 3]])` |
| From a spreadsheet | copy the cells and paste them |
| LaTeX | `\begin{bmatrix} 4 & 1 \\ 6 & 3 \end{bmatrix}` |

Separate the entries of a row with spaces, commas or tabs. Entries can be numbers such as `-6`, `0.25`, `1/3` or `2e-5`. Enter A itself, not A - λI. The end of the result shows how your matrix was read.

### Examples

- `4 1; 6 3` has the eigenvalues **1 and 6**, with the eigenvectors (1, -3) and (1, 2).
- `0 -1; 1 0`, a rotation by 90°, has the complex eigenvalues **i and -i**.
- `3 1; 0 3` has the eigenvalue **3 with multiplicity 2**, but only one independent eigenvector, (1, 0). The matrix is defective.

## How the eigenvectors are scaled

An eigenvector is only fixed up to a factor: if v is one, so is every multiple of v except 0. Another tool or textbook can therefore show different numbers for the same direction. Choose between:

- **Simple numbers.** If the eigenvalue is a whole number or a fraction, you get whole numbers without a common divisor, and the first nonzero entry is positive. Otherwise the last nonzero entry is 1. If the whole numbers would have more than 15 digits, the last nonzero entry is also 1, and a note says so.
- **Length 1.** The squares of the entries add up to 1, and the first nonzero entry is positive. Eigenvectors of the same eigenvalue are at right angles to each other. NumPy and MATLAB also use length 1, but can show the opposite sign or, for complex vectors, another complex factor.

The eigenvectors are right eigenvectors: A v = λ v.

## How it works

The entries are kept as exact fractions, and so is the characteristic polynomial det(λI - A). Its repeated factors are split off exactly. The remaining roots are calculated with a proven error bound. That is why repeated, zero, real and complex eigenvalues are told apart with certainty, and why you see 0 instead of 1e-17.

Whole numbers, fractions and roots of quadratic factors are also shown in exact form, such as (1 + √5)/2. That covers every 2 × 2 matrix, unless its numbers are very long: exact forms with more than 60 characters are left out.

## Limits

- Up to 20 × 20 and 20,000 characters.
- Each number can have 30 significant digits and, unless it is 0, a size from 1e-50 to below 1e50.
- Large matrices with long numbers are rejected. With whole numbers or the same number of decimals everywhere, 20 × 20 works up to about 22 digits per entry. Entries that differ a lot in size or have many different denominators count as longer.
- Write decimals with a point and no thousands separators. A comma always separates entries, so `1,500; 2,300` is a 2 × 2 matrix.
- A space also separates entries. Write the mixed number 1 1/2 as `3/2`, and 1-2 as `-1`.
- Complex entries, symbols and functions such as `sqrt(2)` are not supported.
- Decimals have 2 to 15 significant digits. Whole numbers up to 25 digits are not rounded.
- A characteristic polynomial longer than 1,000 characters is left out.
- There are no left or generalized eigenvectors and no Jordan form.

## FAQ

<details>
<summary>Can a real matrix have complex eigenvalues?</summary>

Yes. They are the roots of a polynomial, and a polynomial with real coefficients can have complex roots. They always come in conjugate pairs a + bi and a - bi. A symmetric real matrix has only real eigenvalues.

</details>

<details>
<summary>Why are there fewer eigenvectors than the multiplicity?</summary>

The multiplicity in the list counts how often the eigenvalue is a root of the characteristic polynomial. It can have fewer independent eigenvectors than that, but at least one. The matrix is then called defective and cannot be diagonalized.

</details>

<details>
<summary>Why does my textbook show a different eigenvector?</summary>

Compare the directions. (1, -3), (-1, 3) and (0.316, -0.949) are multiples of each other, so they are the same answer. If an eigenvalue has several independent eigenvectors, combinations of them are eigenvectors too, and another tool can choose other ones.

</details>

<details>
<summary>How can I check the result?</summary>

Multiply the matrix by the eigenvector. The result must be λ times the eigenvector. Also, the eigenvalues, counted with multiplicity, add up to the trace, and their product is the determinant.

</details>

<details>
<summary>What does an eigenvalue of 0 mean?</summary>

The matrix is singular: its determinant is 0 and it has no inverse. The eigenvectors for 0 are the vectors that the matrix turns into the zero vector.

</details>

<details>
<summary>Why do eigenvalues change so much when I round the entries?</summary>

Repeated eigenvalues are sensitive to small changes. `1/3 0; 0 1/3` has one eigenvalue with multiplicity 2, but with `0.333` in one place there are two different ones. Entries are used exactly as typed, so enter fractions if you know them.

</details>
