## How to enter the polynomial

| Way | Write | Meaning |
|---|---|---|
| Coefficients | `1, 0, -2, 5` | x³ − 2x + 5 |
| Fractions and powers of ten | `1/3 0.25 -2e-5` | (1/3)x² + 0.25x − 0.00002 |
| Polynomial | `x^3 - 2x + 5` or `x³ − 2x + 5` | the same as the first line |
| Product | `(x-1)^2(x+3)` | is multiplied out |
| Equation | `x^3 = 2x - 5` | everything is moved to one side |

Write 0 for every power that is missing. Separate coefficients with commas, spaces or semicolons. The first line of the result shows how your input was read.

### Examples

- `1, -6, 11, -6` has the roots **1, 2 and 3**.
- `1, 0, 0, -1` has the root **1** and the pair **(-1 ± i√3)/2 ≈ -0.5 ± 0.8660254038i**.

## How it works

The coefficients are kept as exact fractions. Repeated roots are split off first with exact arithmetic, so a multiplicity is certain and not guessed from nearby values. The Aberth–Ehrlich method then finds all other roots at once. The precision goes up until an error bound proves every digit shown.

Fractions, and roots of quadratic factors, are also shown in exact form. The factored form splits off all linear and quadratic factors with rational coefficients. A remaining factor of degree 6 or more might split further.

## Limits

- Degree 100 and 5,000 characters. Each number can have 50 significant digits and a size between 1e-150 and 1e150.
- Coefficients must be real. Complex coefficients are not supported.
- Use one variable, but not e, i or j. Names such as `pi` and `sqrt` are not supported, and you cannot divide by the variable.
- Decimals need a point. Numbers with thousands separators are rejected, because `1,500` could also be two coefficients.
- Cubic and higher roots are not shown with radicals, unless they come from a quadratic factor.
- Work is limited. High degrees with large coefficients can take several seconds, and a note says if the search for exact forms stopped early. Roots that are extremely close together can give an error. Expressions with very many products are rejected.

## FAQ

<details>
<summary>How many roots does a polynomial have?</summary>

A polynomial of degree n has exactly n complex roots if repeated roots are counted as often as they occur. Real roots are included in that number. If the coefficients are real, the roots that are not real come in pairs a + bi and a − bi, so an odd degree always has a real root.

</details>

<details>
<summary>What does multiplicity mean?</summary>

It says how often a root occurs. In `(x-1)^2(x+3)` the root 1 has multiplicity 2. The graph touches the x-axis there and does not cross it, as for every even multiplicity.

</details>

<details>
<summary>Why do I get two close roots instead of a double root?</summary>

The coefficients are used exactly as written. If they were rounded, the polynomial no longer has a double root. For example, `9, -6, 1` has the double root 1/3, but `1, -0.6667, 0.1111` has two different roots. Enter fractions such as `2/3` to avoid this.

</details>

<details>
<summary>Why is there no formula for some roots?</summary>

There is no general formula with radicals from degree 5 on (Abel–Ruffini theorem). `x^5 - x - 1` is an example. Such roots are given as decimals, with up to 50 digits.

</details>

<details>
<summary>My coefficients start with the constant. What do I do?</summary>

Set the order to "Constant first". Some software lists coefficients this way, such as numpy.polynomial. This setting has no effect on a typed polynomial.

</details>
