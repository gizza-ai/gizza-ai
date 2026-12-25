## How to type a calculation

| You want | Write | Result |
|---|---|---|
| Add mixed numbers | `2 3/5 + 1 1/2` | 41/10 = 4 1/10 |
| Multiply | `2 1/2 * 3 1/4` (or `×`, `x`) | 65/8 = 8 1/8 |
| Divide fractions | `2/3 ÷ 4/9` (or `:`) | 3/2 = 1 1/2 |
| A part of something | `1/3 of 3/8` | 1/8 |
| Simplify | `42/126` | 1/3 |
| Group and raise to a power | `(3/4 - 1/8)^2` | 25/64 |
| Compare | `3/4 vs 5/7` or `3/4 > 5/7` | 3/4 > 5/7 |
| Decimals | `0.75 + 1/8` | 7/8 |
| Repeating decimals | `0.1(6)` for 0.1666… | 1/6 |

Write a mixed number with one space between the whole number and the fraction. Characters such as `½` and `²` work too. The first line of the result shows how your input was read, with parentheses where the grouping matters.

### Example

`1 1/2 + 2/3` gives **13/6 = 2 1/6 ≈ 2.16666666667**. The steps are 1 1/2 = 3/2, then 3/2 + 2/3 = 9/6 + 4/6 = 13/6.

## Order of calculation

Parentheses come first, then powers, then fraction bars between numbers, then `×`, `÷` and `of` from left to right, then `+` and `-`. A fraction bar binds tighter than `÷`, so `6 ÷ 2/3` is 6 ÷ (2/3) = 9.

Some input has two common readings. The calculator does not guess. It asks you to make it clear:

- `1/2/3` and `1/2 / 3/4`: use `÷` between fractions, as in `1/2 ÷ 3/4`, or add parentheses.
- `2/3^2` and `16^1/2`: write `(2/3)^2` or `2/(3^2)`, and `16^(1/2)` or `(16^1)/2`.
- `2^3^2`: write `(2^3)^2` or `2^(3^2)`.
- `2(3/4)`: write `2 * (3/4)` for the product or `2 3/4` for the mixed number.
- `1,500`: write `1500` or `1.5`. Commas are accepted only where they must be thousands separators, as in `1,234,567`.
- `200 + 10%`: write 10% as `10/100`.

Other input is calculated, and a note tells you the reading. For example, `1-1/2` is a subtraction, `-2^2` is -(2²) = -4 and `1.500` is a decimal.

## Limits

- One calculation or one comparison of two values, with at most 2,000 characters and 50 nested parentheses.
- Numerators and denominators can have 1,000 digits, also in between.
- The decimal value can have 1 to 200 significant digits. Digits before the point are never rounded away.
- A repeating decimal is shown if at most 100 digits repeat, after at most 100 others.
- At most 100 steps are shown. Steps with numbers of more than 40 digits are left out.
- Decimals need a point. Percent signs, variables, `pi` and `sqrt` are not supported.
- A power that is not whole works only if the result is a fraction: `(4/9)^(1/2)` is 2/3, but `2^(1/2)` gives an error. The base must not be negative.

## FAQ

<details>
<summary>How do I add fractions with different denominators?</summary>

Rewrite both with a common denominator, then add the numerators. For 2/3 + 3/4 the least common denominator is 12: 8/12 + 9/12 = 17/12 = 1 5/12. The steps show this for your own numbers.

</details>

<details>
<summary>How do I divide by a fraction?</summary>

Multiply by its reciprocal, which is the fraction turned upside down. 2/3 ÷ 4/9 = 2/3 × 9/4 = 18/12 = 3/2.

</details>

<details>
<summary>How do I turn an improper fraction into a mixed number?</summary>

Divide the numerator by the denominator. The quotient is the whole number and the remainder is the new numerator: 13 ÷ 6 is 2 with remainder 1, so 13/6 = 2 1/6. Every result with a whole part is shown both ways.

</details>

<details>
<summary>What does -2 1/2 mean?</summary>

The minus sign belongs to the whole mixed number, so -2 1/2 = -(2 + 1/2) = -5/2.

</details>

<details>
<summary>Is the result rounded?</summary>

No. The calculation uses whole numbers of any length up to the limit, so the fraction is exact and in lowest terms. Only the decimal value can be rounded, and then it is marked with ≈. Decimals that you type are used exactly as written: 0.33 is 33/100, not 1/3.

</details>
