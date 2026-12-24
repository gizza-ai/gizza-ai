## About this tool

Use this scientific calculator when a basic four-function calculator is not enough. It supports common scientific functions (`sin`, `cos`, `tan`, `log`, `ln`, `sqrt`, `ncr`, `gcd`, and more), constants (`pi`, `e`, `tau`, `phi`, `i`), implicit multiplication (`2pi`, `3(4+5)`), complex arithmetic, named variables, and worksheet-style multi-line evaluation.

Worked examples:

- `sin(90) + cos(0)` with angle unit set to degrees returns `2`.
- `sqrt(-1)` returns `i`.
- `-2^2` returns `-4`: a power is worked out before the minus sign. Write `(-2)^2` for `4`.
- `100000.1 - 100000` returns `0.1`, and `0.1 + 0.2 - 0.3` returns `0`: a number you type is that decimal number, not the nearest binary one.
- A worksheet such as `x = 7`, `y = x^2`, `y + ans` evaluates top-to-bottom and returns each line's result.

The calculation engine is deterministic and runs locally in your browser. It works with exact fractions for as long as it can, and with double-precision numbers, which hold about 15 significant digits, after that. The FAQ below says where the line is.

Supported functions: `sin`, `cos`, `tan`, `sec`, `csc`, `cot`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `ln`, `log`, `log2`, `sqrt`, `cbrt`, `root`, `pow`, `abs`, `sign`, `floor`, `ceil`, `round`, `trunc`, `mod`, `min`, `max`, `hypot`, `gcd`, `lcm`, `ncr`, `npr`, `fact`, `re`, `im`, `arg`, `conj`. `log(x)` is base 10 and `log(x, b)` is base b. For exp(x), write `e^x`.

## Limits and edge cases

- Complex numbers use `i`, for example `2 + 3i` or `sqrt(-1)`.
- Implicit multiplication ranks with `*` and `/`, from left to right: `1/2pi` is `(1/2)*pi`. Write `1/(2pi)` for the other reading.
- Two numbers in a row, such as `2 3` or `1 000`, are rejected. Write `1000`, not `1,000`.
- Roots and logarithms of negative numbers give the principal complex value: `(-8)^(1/3)` and `root(-8, 3)` return `1 + 1.73205080757i`. `cbrt(-8)` returns the real root, `-2`.
- Trig functions honor the selected angle unit. Hyperbolic functions always use their usual unitless definitions. In degrees or gradians, a complex inverse-trig result is converted as a whole, so `cos(acos(2))` is still `2`.
- Factorial is limited to integers from 0 through 170, the safe finite range for double precision.
- Functions that are defined only for real numbers, such as `gcd` or `floor`, return a clear error if passed a complex value.
- `%` means modulo, not percent: `17 % 5` is `2`. The result has the sign of the first number. Input that looks like a percentage, such as `20% + 5`, `20%-5` or `50% 200`, is an error. Write `20/100` for 20 percent. For a negative divisor, write `7 % -3` with these spaces, or `mod(7, -3)`.
- Dividing by zero is an error, also inside a longer expression such as `1/(1/0)`. So are `ln(0)`, `log(0)` and a logarithm to base 0, such as `log(5, 0)`.
- `tan(90)`, `sec(90)`, `csc(180)` and `cot(180)` in degrees have no value and are an error. Inside an expression, only two things accept them: a division, so `1/tan(90)` is `0`, and `atan`, so `atan(tan(90))` is `90`. Anything else, such as `tan(90) + 1` or `min(tan(90), 2)`, is an error.
- A comma only separates the arguments of a function. `max(1,500)` is the larger of 1 and 500. `max(1,000)`, `log(1,000)` and `max(1,000.5)` are errors, because nobody writes `000` for a number of its own. `max(1,500, 2,500)` is an error because of its uneven spaces; `max(1, 500, 2, 500)` and `max(1,500,2,500)` are four numbers.
- `gcd`, `lcm`, `ncr` and `npr` need exact whole numbers, and take two of them. For three, write `gcd(gcd(12, 18), 24)`.
- A typed number or a result above about 1.8e308 is an error, also inside a longer expression: `1e200^2 / 1e300` is one. A result that is not 0 but closer to 0 than about 2.2e-308 is an error too, such as `1e-200^2` or `e^-1000`, unless it is added to a number that it does not change: `1 + 1e-200^2` is `1`.
- Results are rounded half up, so `10.25/2` with two fixed decimals shows `5.13` and `2.675` shows `2.68`. Zeros at the end are left out: `5.00` shows as `5`.
- Names of constants, such as `pi`, cannot be assigned in any spelling. Only `E` and `I` as capitals are free. `X` and `x` are the same variable, unless you assign both.
- In polar format, real results stay plain numbers, such as `-5`.
- For a real number outside the usual range of `asin`, `acos`, `atanh` or `acosh`, the result is complex and follows the formulas `asin(z) = -i ln(iz + sqrt(1 - z^2))`, `acos(z) = pi/2 - asin(z)` and `atanh(z) = (ln(1 + z) - ln(1 - z))/2`: `asin(2)` is `1.57079632679 - 1.31695789692i`, `acos(2)` is `1.31695789692i` and `atanh(2)` is `0.549306144334 - 1.57079632679i`. Some other software gives the opposite sign of the imaginary part there (Python's `cmath`, for one). Both are values of the inverse function.
- The expression and the variables together can hold 100,000 characters.
- Expressions can be nested about 1000 levels deep. Every open bracket, sign and operator counts as one level: 1000 plain brackets work, but `2(3+2(3+...))` uses three levels per bracket, so about 330 of those fit.

## FAQ

<details>
<summary>How do I define and reuse variables?</summary>

Put assignments either in the Variables box or directly in the Expression box. Lines are evaluated from top to bottom, so `x = 7`, then `y = x^2`, then `y + ans` reuses both `x` and the previous result.

</details>

<details>
<summary>Can this calculator handle complex numbers?</summary>

Yes. Use `i` as the imaginary unit: `sqrt(-1)` returns `i`, `2+3i` works through implicit multiplication, and helper functions such as `re`, `im`, `arg`, and `conj` are available.

</details>

<details>
<summary>Which results are exact?</summary>

A number you type, such as `0.1` or `1.5e-3`, is kept as an exact fraction. So are the results of `+`, `-`, `*`, `/`, `%` and `mod`, of powers with a whole-number exponent, and of `abs`, `sign`, `floor`, `ceil`, `round`, `trunc`, `min`, `max`, `re`, `im` and `conj`, when what goes in is exact. That is why `0.1 + 0.2 - 0.3` is `0`, `1/3*3` is `1`, `floor(0.57*100)` is `57` and `1 % 0.1` is `0`. Complex numbers work the same way: `(1+2i)/(3-4i)` is exactly `-0.2 + 0.4i`.

A few functions give exact results where the answer is a fraction again: roots and powers such as `sqrt(0.25)`, `8^(2/3)` and `cbrt(-0.008)`; `abs(3+4i)` and `hypot(3, 4)`; logarithms such as `log(1000)`, `log2(0.125)` and `log(8, 2)`; and `sin`, `cos`, `tan`, `sec`, `csc` and `cot` in degrees or gradians where the value is 0, 1/2, 1 or 2, or the negative of one, such as `sin(30)` and `tan(45)`. In degrees and gradians, whole turns are taken off an exact angle before anything is rounded, so `sin(1e22 + 30)` is `sin(310)`.

Two things end exactness. The first is size: a fraction whose numerator or denominator needs more than about 38 digits. `2^126` is exact and `2^127` is not; `1e40 + 1 - 1e40` gives `0`, because `1e40 + 1` no longer fits. The second is anything irrational: `pi`, `e`, `phi`, `sqrt(2)`, `sin(1)`, `ln(2)` and whatever is computed from them. From there on the calculator uses double-precision numbers.

</details>

<details>
<summary>How accurate are results that are not exact?</summary>

They are double-precision numbers with about 15 to 16 significant digits, and each step can lose a little. The calculator keeps an estimate of the rounding error of every such value and uses it in four ways.

- Digits that the error may have changed are not shown. `sqrt(2)*1e6 - 1414213` shows `0.562373095`: the subtraction cancels 7 of the 16 digits, and the 12 digits a plain double would print end in 3 wrong ones. In the same way `ln(1.0000000001)` shows `0.0000000001`, and `sin(3.14159265358)` shows `9.793e-12`, because the double next to `3.14159265358` is off in the 17th digit.
- A result below 5e-13 that is no larger than its error counts as exactly 0. So `sin(pi)`, `cos(pi/2)` and `sqrt(2)^2 - 2` are `0`. This goes no further than 5e-13: `sin(1e6 pi)` shows `-0.0000000002`, a leftover with one doubtful digit, although the true value is 0.
- `floor`, `ceil`, `round`, `trunc`, `%`, and the whole-number arguments of `fact`, `gcd`, `lcm`, `ncr` and `npr` take a value that is within its error of a whole number for that number: `floor(e^ln(5))` is `5`. `asin`, `acos`, `acosh` and `atanh` do the same at 1 and -1.
- Next to a real or imaginary part, a part that is more than 14 orders of magnitude smaller and no larger than about its own error is not shown, and does not decide between the two sides of a branch cut: `e^(i*pi)` is `-1`.

The estimate is not a proof. It can be too careful and hide a digit that was right, and the last digit shown can be off by one. These are the cases it cannot repair:

- `%` and `mod` need exact numbers that large as well: `7^50 % 1000` is an error, because a double of `7^50` does not hold its last digits.
- A large number that is not exact swallows a small one. `(e^64 + pi) - e^64` gives `0` and not `pi`, because a double near 6e27 has no room for the digits of `pi`. The same happens above the size limit of exact numbers: `1e40 + 1 - 1e40` gives `0`.
- A remainder that was taken for `0` is `0` in everything that follows, so `sin(pi) + 1e-16` is `1e-16`.
- When rounding has left no certain digit at all, one digit is still shown, and it can be far from the true value. `sin(1e6 pi)` above is such a result, and so is `(sqrt(89e12) + 63e-10) - sqrt(89e12)`, which shows `0.000000006` where `0.0000000063` is true. A result with a single digit after a subtraction of nearly equal numbers deserves a second look.
- A typed number is rounded to a double before a function such as `sin` or `ln` sees it, so an angle in radians far above 1e15 leaves `sin`, `cos` and `tan` with few or no meaningful digits, unless a double holds it exactly: doubles that large are more than a radian apart. `sin(e^50)` shows a single digit.
- `floor(log(10^15 - 1))` gives `15` and not `14`, because the logarithm rounds to 15.

</details>

<details>
<summary>Does the precision setting make calculations arbitrary precision?</summary>

No, but it shows every digit there is. The setting controls displayed significant digits, or decimal places in fixed notation. An exact result has as many digits as you ask for, up to 200: `1/7` at 30 digits is `0.142857142857142857142857142857`. A result that is not exact shows 15 digits at most, and fewer if rounding has made the last ones uncertain. Whole numbers that are known exactly, such as `20!` or `2^100`, are shown in full when the setting is 12 or more.

In JSON output, the `real` and `imaginary` fields are plain double-precision numbers and do not follow the setting: the nearest double of an exact result, and at most 15 significant digits of any other.

</details>

<details>
<summary>When does the result use an exponent?</summary>

Auto notation switches to an exponent for very small numbers, such as `1.6e-19`, and for numbers with more digits before the decimal point than the digits setting. For example, `1e12+0.5` shows as `1e12` with 12 digits, and as `1000000000000.5` with 15. Fixed notation never uses one, so a value too small for its decimal places shows as `0`.

</details>
