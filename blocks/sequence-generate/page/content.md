## Examples

| Sequence | Enter | Result |
|---|---|---|
| Fibonacci | 10 terms | 0, 1, 1, 2, 3, 5, 8, 13, 21, 34 |
| Prime numbers | stop at 30 | 2, 3, 5, 7, 11, 13, 17, 19, 23, 29 |
| Arithmetic | first term 3, difference 5, 6 terms | 3, 8, 13, 18, 23, 28 |
| Arithmetic, falling | first term 10, difference -3, stop at 0 | 10, 7, 4, 1 |
| Geometric | first term 27, ratio 1/3, 5 terms | 27, 9, 3, 1, 1/3 |
| Geometric | first term 100, ratio 1.05, 4 terms | 100, 105, 110.25, 115.7625 |
| Triangular numbers | 6 terms | 1, 3, 6, 10, 15, 21 |

Below the list you get the number of the last term, the sum of the listed terms and the formula.

## The sequences

| Sequence | Rule | First terms listed |
|---|---|---|
| Arithmetic | add the common difference | your first term |
| Geometric | multiply by the common ratio | your first term |
| Fibonacci | the sum of the two terms before | 0, 1, 1, 2, 3 |
| Lucas | the same rule with another start | 2, 1, 3, 4, 7 |
| Tribonacci | the sum of the three terms before | 0, 0, 1, 1, 2 |
| Pell | twice the term before plus the one before that | 0, 1, 2, 5, 12 |
| Primes | divisible only by 1 and themselves | 2, 3, 5, 7, 11 |
| Triangular | n(n + 1) / 2 | 1, 3, 6, 10, 15 |
| Squares and cubes | n² and n³ | 1, 4, 9 and 1, 8, 27 |
| Pentagonal | n(3n - 1) / 2 | 1, 5, 12, 22 |
| Hexagonal | n(2n - 1) | 1, 6, 15, 28 |
| Factorials | 1 × 2 × ... × n | 1, 1, 2, 6, 24 |
| Catalan | (2n)! / (n! (n + 1)!) | 1, 1, 2, 5, 14 |

For **even numbers** use arithmetic with first term 2 and difference 2. For **odd numbers** start at 1. For **powers of 2** use geometric with first term 1 and ratio 2.

## What you can enter

- **How many terms**, a value to **stop at**, or both. With neither you get 20 terms, and with only a value you get all terms up to it. With both, the list ends at whichever comes first. A term equal to the value is still listed.
- **In a falling sequence** the value to stop at is the smallest one that can be listed. With a negative ratio, or when all terms are the same, only the number of terms works.
- **Whole numbers, decimals, fractions** such as `1/3` and forms such as `1e6`. If you enter a fraction, terms are written as fractions; otherwise as exact decimals.
- **`1,500` is read as 1500** and `1.500` as 1.5, and a note says so. `1,5` is rejected: write `1.5`.
- **`50%` is rejected as a ratio**, because it could mean 0.5 or 1.5.

## Limits

- Up to 10,000 terms, starting at term number 0 to 10,000. For arithmetic, geometric and prime sequences the first term is number 1.
- The list can be at most 200,000 characters. With the default start and a comma between the terms that is enough for 1373 Fibonacci numbers or 446 factorials. The error says how many terms fit.
- No term can have more than 10,000 digits. In a fraction both parts count together.
- Each number you enter can be at most 100 characters, with exponents from -100 to 100. A geometric sequence cannot use 0 as first term or ratio.

## FAQ

<details>
<summary>Does the Fibonacci sequence start with 0 or with 1?</summary>

Both are in use. This tool starts at F(0) = 0, so the first five terms are 0, 1, 1, 2, 3. For 1, 1, 2, 3, 5 set "Start at term number" to 1. A note under the result shows which start was used.

</details>

<details>
<summary>How do I get only the 100th term?</summary>

Set "Start at term number" to 100 and "How many terms" to 1. For primes this gives 541. For Fibonacci it gives F(100) = 354224848179261915075, which is the 101st number if you count F(0) = 0 as the first.

</details>

<details>
<summary>What is the difference between an arithmetic and a geometric sequence?</summary>

In an arithmetic sequence you add the same number each time, as in 3, 8, 13, 18. In a geometric sequence you multiply by the same number each time, as in 3, 6, 12, 24.

</details>

<details>
<summary>Is 1 a prime number?</summary>

No. A prime has exactly two divisors, 1 and itself, and 1 has only one. The first prime is 2.

</details>

<details>
<summary>Are large terms rounded?</summary>

No. Every digit is shown and is exact. Decimals are exact too: 0.1 added three times gives 0.3, not 0.30000000000000004.

</details>

<details>
<summary>How do I put the terms in a spreadsheet?</summary>

Choose "New line" between the terms, select the list and paste it into a column. Spreadsheets keep only about 15 digits of a number, so format the column as text first if the terms are longer.

</details>
