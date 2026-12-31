## About this calculator

This free online calculator evaluates arithmetic expressions instantly, right
in your browser. Nothing is sent to a server — the math runs locally, works
offline, and needs no sign-up.

### Supported operations

- Add, subtract, multiply, divide: `+`, `-`, `*`, `/` (`×`, `÷` and `−` work too)
- Parentheses for grouping: `(1 + 2) * 3`
- Powers with `^`: `2^10`
- Remainder with `%`: `10 % 3` → `1`. It is not a percent sign: for 50% of 200,
  write `50/100*200`
- Functions: `sqrt`, `sin`, `cos`, `tan`, `ln`, `abs`, and the others listed below

Always write the `*` in a multiplication: `2*(3+4)`, not `2(3+4)`. Write large
numbers without separators: `1000`, not `1,000`.

### Examples

- `2 + 2 * 3` → `8`
- `sqrt(16)` → `4`
- `3.14 * 2^2` → `12.56`

### FAQ

<details>
<summary>Is it really free?</summary>

Yes — and private. Your input never leaves your device.

</details>

<details>
<summary>Does it work offline?</summary>

Yes, once the page has loaded.

</details>

<details>
<summary>What happens if I divide by zero?</summary>

You get an error, not `Infinity`. Any expression whose result is non-finite —
`1/0`, huge overflows, `sqrt(-1)` — is rejected with a clear message instead of
returning a misleading number. That also holds inside an expression, as in
`1/(1/0)`, and for `tan(pi/2)` or `1/sin(pi)`.

</details>

<details>
<summary>Which functions and constants can I use?</summary>

The functions are `sqrt`, `abs`, `exp`, `ln`, `sin`, `cos`, `tan`, `asin`,
`acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`,
`floor`, `ceil`, `round`, `signum`, `min` and `max`. Angles are in radians. The
constants are `pi` and `e` — for example `sin(pi/2)` or `e^2`.

`signum` gives the sign of a number: `1`, `-1`, or `0` for zero. `round` rounds
halves away from zero: `round(2.5)` → `3`.

There is no `log`, `log10` or factorial. `ln` is the natural logarithm; for base
10, divide by `ln(10)`: `ln(100)/ln(10)` → `2`.

</details>

<details>
<summary>How precise are the results?</summary>

Results are rounded to 15 significant digits. Decimals of 10^15 or more are
rounded to a whole number, and decimals above 10^12 keep every digit if they can
be shown exactly: `1e15+0.3` → `1000000000000000.3`.

Decimals and `+ - * / ^ %` are worked out as fractions, so small results stay
right next to large numbers: `1.38e-23*(273+27)` → `4.14e-21`. Functions, `pi`
and `e` carry rounding noise. A result that is 0 apart from that noise, such as
`sin(pi)`, is shown as `0`, and digits lost to it are left out.

With only whole numbers and `+ - * / ^ %`, whole results are exact below 2^127
(about 1.7 × 10^38): `123456789*987654321` → `121932631112635269`. Other results
of 2^53 (about 9 × 10^15) or more are shown in scientific notation with 15 digits:
`1e19/3` → `3.33333333333333e+18`.

</details>
