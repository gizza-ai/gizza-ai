## Example

You measure a pendulum: length L = 1.000 ± 0.002 m, period T = 2.006 ± 0.004 s. What is g?

- **Formula:** `g = 4*pi^2*L/T^2`
- **Values:** `L = 1.000 ± 0.002` and `T = 2.006 ± 0.004`
- **Result:** g = 9.811 ± 0.044 m/s²

| Variable | Slope | Effect | Share |
|---|---|---|---|
| L | 9.8107 | 0.01962 | 20.1% |
| T | −9.7813 | 0.03913 | 79.9% |

The period causes 80% of the squared uncertainty, so a better stopwatch helps more than a better ruler.

## How it is calculated

The tool uses the first-order law of propagation of uncertainty from the GUM (JCGM 100:2008):

- For each variable, it finds the slope of the whole formula (the partial derivative) at your values.
- Slope × uncertainty is the effect of that variable on the result.
- The uncertainty of the result is the square root of the sum of the squared effects. With correlations, 2 × r × both signed effects is added for each pair.

Because the slope belongs to the whole formula, a variable that appears twice is handled correctly: `x - x` has no uncertainty, and `x*x` has twice the relative uncertainty of x. Rules for each operation get both wrong.

**The check.** The method treats the formula as a straight line near your values. A simulation with 20,000 random draws from normal distributions tests this. You get a warning if the range of its middle 68% differs from the first-order range by more than 10% of the uncertainty. For `x^2` at x = 0 ± 0.1, the slope is zero and the method would give ± 0, so you get the simulated range instead.

## What you can enter

**Values**, one variable per line:

| You write | Meaning |
|---|---|
| `x = 5.1 ± 0.2` or `5.1 +/- 0.2` | 5.1 with uncertainty 0.2 |
| `x = 5.1(2)` | the same: the brackets count in the last digit |
| `x = 5.1(0.2)` | the same: both numbers have one decimal |
| `x = 5.1 ± 2%` | 2% of 5.1, so ± 0.102 |
| `x = (5.1 ± 0.2)e-3` | the power of ten belongs to both numbers |
| `x = 5.1` | exact, no uncertainty |

- Use the same kind of uncertainty for all variables, normally one standard deviation. Divide a 95% or k = 2 uncertainty by 2 first, and a tolerance ±a with equal chances everywhere by √3.
- Leave out units, and convert first: 19.7 mA is 0.0197 if the voltage is in volts.
- `5,1` is read as 5.1, with a note. `1,500` is refused, because it could be 1500 or 1.5.
- `0.0123(1.5)` is refused, because it could be ± 1.5 or ± 0.00015.
- `5.1 ± 0.2 × 10^-3` is refused, because the power could belong to one number or both.

**Formula:** `+ - * / ^`, brackets, `pi`, `e`, and the functions `sqrt cbrt abs exp ln log10 log2 sin cos tan asin acos atan atan2 sinh cosh tanh asinh acosh atanh`.

- `2x` and `x y` are products, and a note shows how the formula was read. `xy` is one name. `1/2x` is refused, because it has two readings.
- `log` is refused, because it means ln for some people and log10 for others.
- `-x^2` is −(x²). Capital and small letters are different.
- `e` is 2.71828, unless you give your own value for e.

**Angles:** choose degrees or radians for sin, cos and tan and for the results of asin, acos, atan and atan2. In degrees, the uncertainty of the angle is in degrees too. An angle outside these functions, as in `r*theta`, is not converted.

**Correlations:** one pair per line, such as `r(V, I) = -0.36`. Pairs you leave out are independent. Divide a covariance by both uncertainties first. A correlation with an exact value has no effect.

## Limits

- 30 variables. The formula can have 1,000 characters and 100 levels of brackets; values and correlations 10,000 characters each.
- Values and uncertainties from 1e-100 to 1e100. A coverage factor from 1 to 10.
- One uncertainty per value. Different values for plus and minus are not possible.
- At a point without a slope, such as `sqrt(x)` or `abs(x)` at 0, you get an error.
- It does not find the uncertainty of repeated readings, and does not fit data.

## FAQ

<details>
<summary>What is the share of a variable?</summary>

The part of the squared uncertainty that comes from this variable. Without correlations, the shares add up to 100%. Improve the measurement with the largest share first. With correlations, the shares can be above 100%, and the share of the correlations is the rest.

</details>

<details>
<summary>How are the value and the uncertainty rounded?</summary>

The uncertainty gets one or two significant digits, as you choose, and the value gets the same number of decimals: 9.8107 ± 0.0438 becomes 9.811 ± 0.044. A half is rounded away from zero, so 2.5 becomes 3 and −2.5 becomes −3. Use the unrounded numbers if you calculate further.

</details>

<details>
<summary>What does 9.811(44) mean?</summary>

The digits in brackets are the uncertainty in the last digits of the value, so 9.811(44) is 9.811 ± 0.044.

</details>

<details>
<summary>When do I need correlations?</summary>

When two values share an error, for example because the same instrument or the same calibration was used for both. If you leave them out, the uncertainty can be too large or too small. In the resistance example above, it drops from 0.19 to 0.070 Ω. The GUM (table H.3) has 0.071 Ω, because it uses correlations that are not rounded.

</details>

<details>
<summary>Why do I get a different result with maximum errors?</summary>

Some school rules add the effects directly instead of adding their squares. That gives the worst case, in which all errors push the same way. This tool combines standard uncertainties, which gives a smaller number.

</details>

<details>
<summary>What does the coverage factor do?</summary>

It multiplies the uncertainty of the result. With k = 2, about 95% of the possible values are inside the range, if the result is normally distributed. The extra line is called the expanded uncertainty.

</details>
