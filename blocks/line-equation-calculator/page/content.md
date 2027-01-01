## Example

Find the line through (1, 2) and (4, 3).

- **Input:** point `(1, 2)`, second point `(4, 3)`
- **Slope:** (3 − 2)/(4 − 1) = 1/3
- **Slope-intercept form:** y = (1/3)x + 5/3
- **Point-slope form:** y - 2 = (1/3)(x - 1)
- **Standard form:** x - 3y = -5

The result also has the angle (18.43494882°), both intercepts, the distance between the points (√10), the midpoint and the steps.

## What to enter

| You know | Fill in |
|---|---|
| Two points | Point and second point |
| A point and the slope | Point and slope |
| The slope and the y-intercept | Slope and y-intercept |
| A point and the y-intercept | Point and y-intercept |
| An x-intercept, such as 3 | It is the point `(3, 0)` |
| An equation in any form | Equation |

If you enter more than you need, the extra values are checked. If one does not fit the line, you get an error that names it.

For a **parallel or perpendicular line**, enter the first line and then the other point in the last field.

## The forms of a line

- **Slope-intercept form, y = mx + b:** m is the slope and b is where the line crosses the y-axis.
- **Point-slope form, y - y1 = m(x - x1):** uses the first point you entered. Without a point, it uses the y-intercept.
- **Standard form, Ax + By = C:** A, B and C are whole numbers without a common factor, and A is not negative.
- **Vertical line, x = c:** it has no slope and no slope-intercept or point-slope form.

## How to write numbers

- Fractions `-3/4`, mixed numbers `1 1/2`, decimals `0.5` and short calculations `(5-2)/7` all work, and the result is exact.
- **Write 1/3 and not 0.333.** A decimal is taken as it is, so 0.333 is 333/1000. A note reminds you.
- **Decimal commas:** `1,5` is read as 1.5, with a note. In a point, separate x and y with a semicolon: `(1,5; 2,5)`. The point `1,5, 2,5` is refused.
- **A y-intercept is one number:** for (0, 5), enter `5`. `(0,5)` is refused as a slope, as an intercept and in an equation, because it could be a point or 0.5.
- `1,500` as a slope or in an equation is refused, because it could be 1500 or 1.5. As a point it is (1, 500), and `1,234.5` is (1, 234.5), with a note.
- `1 1/2` as a point is refused, because it could be the point (1, 1/2) or one and a half.
- In an equation, `1/2x` is read as (1/2)x, with a note. `x/2y`, `1/2/3x` and `2 x 3` are refused; use `*` and parentheses.
- `f(x)` and `y(x)` are read as y. For `y(x)` there is a note, because it could also be y times x.
- `2x + 3` without an equals sign is read as y = 2x + 3, with a note. `3x + 2 = 8` has no y, so it is a vertical line.

## Limits

- Numbers must be fractions or decimals. Write roots and pi as decimals, and replace letters such as m and b with numbers.
- An equation can have only x and y, without powers, inequalities, or division by x or y. Parentheses can be nested 20 deep.
- A numerator and a denominator can have at most 20 digits, and a field at most 500 characters.
- Angles and long decimals are rounded to 10 significant digits; ≈ marks rounded values. The fractions are always exact.
- If the points have very long coordinates, the distance may be shown only as a decimal.
- The slope is a number, not an angle or a percentage. For 50%, enter 0.5.

## FAQ

<details>
<summary>How do I find the equation of a line from two points?</summary>

Divide the difference of the y values by the difference of the x values. That is the slope m. Then b = y1 − m × x1. For (3, 4) and (0, −3), m = 7/3 and b = −3, so the line is y = (7/3)x - 3.

</details>

<details>
<summary>What if both points have the same x?</summary>

Then the line is vertical. The slope would be a division by zero, so it is undefined, and the equation is x = c. For (1, −3) and (1, 4) it is x = 1. To enter a vertical line with one point, use `undefined` as the slope.

</details>

<details>
<summary>What is the difference between slope 0 and no slope?</summary>

A slope of 0 is a horizontal line, such as y = 4. An undefined slope is a vertical line, such as x = 4. "No slope" is used for both, so it is refused here. Enter `0` or `undefined`.

</details>

<details>
<summary>How do I get the slope of a perpendicular line?</summary>

Turn the fraction over and change the sign: the perpendicular to a slope of 5/3 has the slope −3/5. A parallel line has the same slope. The perpendicular to a horizontal line is vertical.

</details>

<details>
<summary>Why are there two angles for a negative slope?</summary>

A line that falls with a slope of −1 is 45° below the x-axis, written as −45°. Measured counterclockwise from the x-axis, the same line is at 135°. Textbooks use both.

</details>

<details>
<summary>Can I enter more than two points?</summary>

No. Three or more points are usually not on one line. To find the line that fits many points best, use a least-squares regression.

</details>
