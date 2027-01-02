## Example

Solve x³ − 2x − 5 = 0, the equation Newton himself used.

- **Input:** equation `x^3 - 2x - 5 = 0`, method *Newton's method*, start `2`
- **Result:** x = 2.0945514815423 after 5 iterations, with every step in a table

The scan finds the same root without a start. For `tan(x) = x` from 0 to 10 it finds 0, 4.4934094579091 and 7.7252518369377, and it lists the places near 1.57, 4.71 and 7.85 separately: the sign changes there, but they are poles and not roots.

## Which method?

| Method | Needs | Finds | Good for |
|---|---|---|---|
| Scan | nothing, or an interval | all roots it comes across | most questions |
| Bisection | an interval with different signs at its ends | one root | checking homework; slow but safe |
| Newton | a start near the root | one root, or none | checking homework; very fast near a root |

**Scan** calculates f at 20,000 points of the interval or more. A very long formula gets fewer; the notes give the size of the steps. Where the sign changes, Brent's method finds the root in a few steps. Where f comes close to zero and turns back, the lowest point is checked, so double roots such as x = 1 in (x − 1)² = 0 are found too.

**Bisection** halves the interval and keeps the half where the sign changes. It stops when half the interval is smaller than the tolerance, or when the computer has no number left between its ends; a note then says that the tolerance was not reached.

**Newton's method** follows the tangent: the next x is x − f(x)/f′(x). The slope is calculated exactly from the formula, not from a difference. It stops when a step is smaller than the tolerance.

Every result is checked. A sign change alone does not prove a root, because f can also jump there.

## What the result says

- **f(x) = 8.88e-16** is the residual: left side minus right side at the root. It is rarely exactly 0, because computers round.
- **touches zero** means that f has the same sign on both sides, such as x² at 0. That is a double root.
- **at the edge of the real values** is a root where f ends, such as √(x − 2) at 2.
- **±** says how far off x can be. It appears if the root is not certain to 12 digits, for example because bisection or Newton's method stopped at the tolerance, or if 14 digits are not enough to tell the root from another one next to it. The line **in full precision** then gives the root itself.
- **From ... to ...** is a stretch where f is zero, such as |x| = x for all positive x, or where rounding errors hide whether it is. At most 10 are listed.
- **Not roots** lists poles, jumps and holes, at most 20 of them. A hole is an x without a value, such as x = 1 in (x² − 1)/(x − 1) = 2, where both sides of the fraction are 0.

## How to write an equation

| You want | Write |
|---|---|
| 2x, 2(x + 1), (x + 1)(x − 1) | as it is |
| x times eˣ | `x*e^x` |
| Power | `x^3`, `x^(1/2)`, `x²` |
| Root | `sqrt(x)`, `cbrt(x)`, `x^(1/5)` |
| Logarithm | `ln(x)`, `log10(x)`, `log2(x)`; for any other base `log_3(x)`, `log_0.5(x)` or `log_(1/2)(x)` |
| Trigonometric | `sin` `cos` `tan` `sec` `csc` `cot`, inverse `asin(x)` or `arcsin(x)` and so on |
| Hyperbolic | `sinh` `cosh` `tanh` `sech` `csch` `coth`, inverse `asinh(x)` and so on |
| Absolute value | `abs(x)`, or x between two vertical bars |
| Powers of ten | `1e-12` or `10^(-12)` |

`e` is 2.71828... and `pi` is 3.14159.... The unknown can be any other letter, a Greek name such as `theta`, or a name such as `x_1`. The line **Read as** shows how the equation was understood.

These have two meanings, so they are refused, and the message shows how to write each one: `log(x)`, `1/2x`, `x^1/2`, `e^2x`, `xe^x`, `x2`, `sin^-1(x)`, `1,500` and `0,5`. A note says how `-x^2`, `x^2^3`, `x^2/3`, `sin^2(x)`, `1e5` and `y = x^2 - 4` were read.

## Limits

- **The scan cannot prove that it found everything.** It can miss roots outside the interval, and pairs of roots that are closer together than its steps. If you expect more, use a smaller interval.
- Without an interval, −1,000,000,000 to 1,000,000,000 is searched, most finely from −10 to 10. If there would be more than 20 roots, the search stays closer to 0. The first line of the result says which interval it was.
- At most 100 roots are listed, and at most 100 steps are made. Long tables are shortened here. Very slow equations stop at a work limit, and a note says where.
- Only real roots and one unknown. No systems of equations, inequalities, derivatives, integrals or factorials.
- Results are decimals with 14 digits, not exact forms such as √2. There are more digits only if two roots, or a root and a pole, would look the same otherwise.
- An equation has at most 500 characters, 40 nested brackets and 30 digits in a number, and powers of ten go up to 1e100. The interval and the start are from −1e15 to 1e15, and the tolerance from 1e-15 to 1.
- Angles are in radians unless you choose degrees. That also applies to the results of `asin`, `acos` and `atan`.
- `x^(1/3)` is the real cube root, also for negative x. A decimal power such as `x^0.2` has no value for negative x; write `x^(1/5)` for the real root.

For a polynomial, the Polynomial Roots tool finds all roots, also complex ones, with their multiplicity.

## FAQ

<details>
<summary>Why does it say that there is no real root?</summary>

Many equations have none: x² + 1 = 0 has only complex solutions, and eˣ is never 0. It can also mean that the root is outside your interval. Leave the interval empty to search a wide range.

</details>

<details>
<summary>Why does bisection refuse my interval?</summary>

It needs f to be positive at one end and negative at the other. The message shows both values. If they have the same sign, there is no root in between, or an even number of them. The scan has no such condition.

</details>

<details>
<summary>Why did Newton's method not find a root?</summary>

The steps can go round in circles, run away, or land where the slope is zero or f has no value. For x³ − 2x + 2 = 0 and the start 0, they repeat 0, 1, 0, 1 forever. Another start usually helps; −2 finds the root −1.7692923542386.

</details>

<details>
<summary>Why is tan(x) = 0 not solved by x = π/2?</summary>

The sign of tan(x) changes there, and a simple bisection would stop at that place. But the values grow without limit instead of getting close to 0. It is a pole, so it is listed under "Not roots".

</details>

<details>
<summary>How many steps does bisection need?</summary>

Each step halves the error, so ten steps give about three more digits. From 1 to 2 with a tolerance of 0.0001 it takes 14 steps. Newton's method roughly doubles the number of right digits with each step near a simple root.

</details>

<details>
<summary>Why does my root have only a few digits?</summary>

If a formula subtracts large, nearly equal numbers, rounding hides the exact place. x³ − 3.9x² + 5.07x − 2.197 = 0 gives 1.3 ± 0.00003, but the same equation as `(x-1.3)^3 = 0` gives 1.3 without any doubt.

</details>
