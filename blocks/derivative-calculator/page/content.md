## Example

Find the derivative of x³ · sin(2x).

- **Input:** function `x^3 * sin(2x)`, variable `x`, order `1`
- **Result:** f'(x) = 2\*x^3\*cos(2\*x) + 3\*x^2\*sin(2\*x)
- **Steps:** the power rule for x³, the chain rule for sin(2x), then the product rule for both

With `pi/4` as the point, the result also has the exact slope there, 3\*pi^2/16 ≈ 1.8505508252.

## How to write a function

| You want | Write |
|---|---|
| 2x, 2(x + 1), (x + 1)(x − 1) | as it is |
| x times y | `x*y` |
| Power | `x^3`, `x^(1/2)`, `x²` |
| Root | `sqrt(x)`, `cbrt(x)`, `x^(1/5)` |
| Exponential | `e^x`, `exp(x)`, `2^x` |
| Logarithm | `ln(x)`, `log10(x)`, `log2(x)`, `log_3(x)` for any base |
| Trigonometric | `sin` `cos` `tan` `sec` `csc` `cot` |
| Hyperbolic | `sinh` `cosh` `tanh` `sech` `csch` `coth` |
| Inverse | `asin(x)` or `arcsin(x)`, `atan(x)`, `asinh(x)` and so on |
| Absolute value | `abs(x)`, or x between two vertical bars |

`e` is 2.71828... and `pi` is 3.14159.... Every other letter is a variable, and `x` and `X` are different. A longer name must be Greek, such as `theta`, or have an underscore, such as `v_max` or `x_1`.

## Input with two meanings

These are refused, and the message shows how to write each meaning:

- `log(x)`: the natural logarithm in calculus books, base 10 on many calculators.
- `xy`, `x2`, `ex`, `xsin(x)`: a name, a product or a power.
- `1/2x`, `e^2x`, `x^1/2`: it is not clear where the fraction or the power ends.
- `sin^-1(x)`: the inverse function or 1/sin(x).
- `1,500` and `0,5`: write decimals with a point and leave out thousands separators.
- `y(x)` and `f(x)`: an unknown function or a product.

These are accepted: `-x^2` is −(x²), `x^2^3` is x^(2^3), `x^2/3` is (x²)/3 and `sin^2(x)` is (sin(x))². A note says how they were read. The line **Read as** always shows the whole function as it was understood.

## The rules in the steps

| Rule | Derivative |
|---|---|
| Power | (x^n)' = n · x^(n−1) |
| Product | (u · v)' = u' · v + u · v' |
| Quotient | (u/v)' = (u' · v − u · v')/v² |
| Chain | f(u)' = f'(u) · u' |
| Exponential | (a^x)' = a^x · ln(a) |
| General power | (u^v)' = u^v · (v' · ln(u) + v · u'/u) |

Each step is a complete derivative of one part, from the inside to the outside.

## Limits

- A function has at most 500 characters, 40 nested brackets and 30 digits in a number.
- The order is at most 10. A result has at most 5000 characters. Formulas grow quickly at higher orders; the message then says which order still fits. At most 40 steps are listed, and the result of a step is left out if the line is longer than 400 characters.
- Angles are in radians. For degrees, write `sin(pi*x/180)`.
- All calculations use real numbers. `x^(1/3)` is the real cube root, also for negative x. `acot` has values from 0 to pi.
- One variable at a time. For a mixed derivative, enter the result again with the other variable.
- Decimals have up to 12 significant digits, and fewer if digits cancel in the calculation.
- There are no integrals, limits, implicit differentiation, factorials or piecewise functions.

## FAQ

<details>
<summary>Why does my book have a different answer?</summary>

The same derivative can be written in many ways. For ln(cos(x)), both −tan(x) and −sin(x)/cos(x) are right. To compare two answers, calculate both at two or three points: if they agree everywhere, they are the same function.

</details>

<details>
<summary>What is a partial derivative?</summary>

It is the derivative for one variable while all others stay constant. For x²y + sin(xy) and the variable y, x is a constant, so the result is x² + x·cos(xy). Set the variable to choose. If you leave it empty and the function has an x, x is used, and a note says so.

</details>

<details>
<summary>How do I differentiate x^x?</summary>

The power rule needs a constant exponent and the exponential rule a constant base, so neither works. The general power rule gives x^x · (ln(x) + 1). At x = 2 that is 4 · (ln(2) + 1) ≈ 6.77258872224.

</details>

<details>
<summary>Why is there no value at my point?</summary>

Either the function itself has no real value there, such as ln(x) at −1, or its graph has a corner, a jump or a vertical tangent, such as |x| at 0 or the cube root at 0. The result says which one it is.

</details>

<details>
<summary>What is the derivative of |x|?</summary>

It is 1 for positive x and −1 for negative x, and there is none at 0. In one formula that is `abs(x)/x`.

</details>

<details>
<summary>Can it find the slope of a tangent line?</summary>

Yes. Enter the x value as the point. The result is the slope m, and "the function there" is the height f(a). The tangent line is y = f(a) + m · (x − a).

</details>
