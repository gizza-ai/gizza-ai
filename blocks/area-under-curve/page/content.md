## Example

Integrate x³ − x from −1 to 2.

- **Input:** function `x^3 - x`, from `-1`, to `2`
- **Result:** integral 2.25, total area 2.75

Between 0 and 1 the curve is below the x-axis. The integral counts that part (0.25) as negative, the total area counts it as positive: 2.5 − 0.25 = 2.25 and 2.5 + 0.25 = 2.75. The plot shows the parts in two colors.

For the points (0, 0), (1, 1), (2, 4), (3, 9), (4, 16) the trapezoid rule gives 22 and Simpson's rule 21.3333. They lie on y = x², where the exact area is 64/3 = 21.3333.

## Integral or area?

| | Below the x-axis counts | sin(x) from 0 to 2π |
|---|---|---|
| Integral (signed) | negative | 0 |
| Total area (unsigned) | positive | 4 |

If the curve does not go below the x-axis, both are the same. If From is larger than To, the integral changes its sign and the total area does not.

For the area **between two curves**, enter their difference, such as `x - x^2` from 0 to 1, and read the total area.

## How to write a function

| You want | Write |
|---|---|
| 2x, 2(x + 1), x(x + 1) | as it is |
| x times eˣ | `x*e^x` |
| Power, root | `x^3`, `x²`, `sqrt(x)`, `cbrt(x)`, `x^(1/5)` |
| Exponential | `e^(-x^2)`, `exp(-x/2)` |
| Logarithm | `ln(x)`, `log10(x)`, `log2(x)`, `log_3(x)` for any base |
| Trigonometric, **in radians** | `sin` `cos` `tan` `sec` `csc` `cot` `asin` `acos` `atan` |
| Hyperbolic | `sinh` `cosh` `tanh` `sech` `csch` `coth` `asinh` `acosh` `atanh` |
| Absolute value | `abs(x)`, or x between two vertical bars |
| Limits | `0`, `-2.5`, `pi/2`, `sqrt(2)`, `inf`, `-inf` |

`e` is 2.71828... and `pi` is 3.14159.... The variable can be another letter, such as `t`. The line **Read as** shows how the function was understood.

These have two meanings, so they are refused, and the message shows how to write each one: `log(x)`, `1/2x`, `x^1/2`, `e^-x^2/2`, `e^2x`, `xe^x`, `x2`, `sin^-1(x)`, `1,500` and `0,5`. A note says how `-x^2`, `x^3/2` and `sin^2(x)` were read.

## How to paste data

- One point per line, with a comma, semicolon, tab or space between x and y. Or write `(0, 0), (1, 1), (2, 4)`, or two rows, first x and then y.
- A heading is left out. Points in any order are sorted by x. Notes say so.
- Decimal commas work with a semicolon or tab between x and y: `0,5; 1,25`. There, a number such as `1,500` is refused, unless other numbers in the data show what the comma means. Alone on a line, `1,500` is the point x = 1, y = 500.
- Units (`5 m`) are left out if the same one is behind every value of the column. Fractions (`1/2`) and powers of ten (`1e3`) are calculated. Anything else behind the digits, such as `2k` or `1_000`, is refused.
- Two y values at the same x are a vertical step. Repeated measurements should be replaced by their mean first.

**Trapezoid rule:** straight lines between the points. **Simpson's rule:** a parabola through each three points, also with uneven spacing. With an even number of points, the last interval gets the parabola through the last three points, as in SciPy. Simpson's rule is better for smooth curves, the trapezoid rule is safer for noisy data, steps and very uneven spacing.

## Limits

- The results are decimals with up to 12 digits. There is no antiderivative: for x² you get a number, not x³/3.
- Peaks, corners and poles that show in the formula are found. Something very narrow that does not show there can still be missed. Enter its place under Break points.
- A value with **±** is only known to that error. A **WARNING** says what is not sure.
- A computer keeps about 16 digits. Close to a pole few of them are left: 1/(1 − x)² from 0 to 0.9999999999 is shown with an error of some tens of thousands in 10,000,000,000.
- A function that repeats itself, such as sin(x), can have any number of waves. Otherwise some thousands are possible. Far more, such as sin(x²) from 0 to 1000 or sin(1000000/x) near 0, are refused.
- A function has at most 500 characters and 40 nested brackets. Limits go from −1e15 to 1e15, or to infinity. There can be 50 break points.
- Data have at most 10,000 points and 300,000 characters. The area goes from the first to the last x and not beyond.
- One variable only. No multiple integrals, piecewise functions or factorials.

## FAQ

<details>
<summary>Why is there no result for 1/x from −1 to 1?</summary>

The area on each side of 0 is infinite, so the integral diverges. The two sides look as if they cancel to 0, but that number is the Cauchy principal value and not the integral. A calculator that does not check for this shows it, or a random large number.

</details>

<details>
<summary>Can the area be finite if the curve goes to infinity?</summary>

Yes. 1/√x goes to infinity at 0, but the area from 0 to 1 is exactly 2. What matters is how fast the curve grows: 1/xᵖ has a finite area next to 0 if p is smaller than 1. Towards infinity it is the other way round, and p must be larger than 1.

</details>

<details>
<summary>How is the integral calculated?</summary>

With adaptive Gauss-Kronrod quadrature, the method of the QUADPACK library. Each piece is calculated with 10 and with 21 points, and pieces where the two differ are halved. Next to poles and towards infinity, the pieces form a series, and its limit is found by extrapolation. The same series shows whether the integral converges.

</details>

<details>
<summary>How sure is the error estimate?</summary>

For ordinary functions the real error is smaller than the estimate. It cannot include something that was never seen, such as a very narrow peak between the calculated points. Look at the plot: if a feature that you expect is missing, add a break point there.

</details>

<details>
<summary>Which unit does the area have?</summary>

The unit of x times the unit of y. Speed in m/s over time in s gives a distance in m. Power in kW over hours gives energy in kWh.

</details>

<details>
<summary>Can I use it for the AUC of a drug concentration or a ROC curve?</summary>

For a concentration over time, yes: the result is the linear trapezoidal AUC from the first to the last sample. There is no logarithmic rule and no extrapolation to infinity. For a ROC curve, the [ROC AUC calculator](/tools/roc-auc-calculator/) works from scores and labels. If you already have the points of the curve, enter the false positive rate as x and the true positive rate as y here.

</details>
