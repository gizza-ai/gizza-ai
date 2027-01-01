## Example

```
max 3x + 5y
x + 2y <= 14
3x - y >= 0
x - y <= 2
```

Result: the maximum is **38** at **x = 6, y = 4**, and this is the only optimal solution. The first and last constraints are binding. The second has a slack of 14. One more unit in the first limit (15 instead of 14) would raise the maximum by 8/3.

## How to write a problem

| You want | Write |
|---|---|
| The goal | `max 3x + 5y` or `min 2a + b` |
| Constraints | `x + 2y <= 14`, `3x >= y + 1`, `x + y = 10` |
| Everything on one line | `max x + y; x + 2y <= 14; x <= 5` |
| Two limits at once | `0 <= x <= 5` |
| Variables that can be negative | `x free` or `x, y free` |
| Your own names | `max 45 tables + 80 chairs` |
| Labels | `labor: 2x + y <= 10` |

`subject to` and `s.t.` also work between the objective and the constraints, and ≤ and ≥ can be used for `<=` and `>=`.

## How your input is read

- **Variables are >= 0** unless the problem says otherwise, as in most textbooks. Some solvers do not do this. Add `x free`, or choose "Can be negative" for all variables whose sign you do not state. A negative lower limit such as `x >= -5` also replaces `x >= 0`, with a note.
- `2x`, `2 x` and `2*x` are the same. Write the factor before the variable.
- `x2` is a variable of its own, not x squared. `1/2x` means (1/2)x.
- Names are letters with optional digits at the end, such as `x1` or `tables`. Write several words as `oak_tables`. `xy` is an error if x and y are also variables, because it could be a product.
- Write decimals with a point and no thousands separators. `1,500` is an error, because the comma could mean three things.
- `<` is read as `<=` and `>` as `>=`, with a note.

The end of the result shows how your problem was read. Check it if the answer surprises you.

## How to read the result

- **Slack** is the distance between the two sides of a constraint. A constraint with slack 0 is **binding**: it limits the optimum.
- **Shadow price** is how much the optimum changes per unit added to the right-hand side, for small changes. It is left out, with a note, if more limits than necessary meet at the optimum, because it might not be unique then.
- **Other optimal solutions** are mentioned if they exist, with one of them as an example.
- **Infeasible** means that no point meets all constraints. The result lists constraints that contradict each other.
- **Unbounded** means that the objective can improve without limit. Often a constraint is missing.

## Limits

- Up to 20 variables, 30 constraints (not counting `x >= 0`) and 20,000 characters.
- Numbers can have 20 significant digits and, unless 0, a size from 1e-30 to below 1e30. Large problems with long numbers can take some seconds, or are rejected if they take too long to solve exactly.
- No whole-number or yes/no variables (integer programming), powers, products of variables, absolute values or "not equal".
- Decimal values are rounded to 10 significant digits. Exact fractions with more than 40 characters are left out.

## FAQ

<details>
<summary>How does the solver work?</summary>

It uses the two-phase simplex method. The first phase finds a point that meets all constraints, and the second moves from corner to corner until the objective cannot improve. All numbers are exact fractions, so nothing is rounded on the way. At corners where a step gains nothing, Bland's rule prevents endless cycling.

</details>

<details>
<summary>Can I get a whole-number solution?</summary>

No. All variables can be fractions. If the solution happens to be whole, it is also the best whole-number solution. Otherwise, rounding it can break a constraint or miss the best one, so you need an integer programming solver.

</details>

<details>
<summary>Why does another solver give a different solution?</summary>

First compare the optimum. If it is the same, there are several optimal solutions, and each solver shows one of them. If it is different, check whether both treat the variables as >= 0.

</details>

<details>
<summary>What is a constraint without variables?</summary>

Something like `0 >= 2`, or `x - x <= 3` after simplifying. It either always holds and changes nothing, or never holds and makes the problem infeasible. A note tells you which.

</details>

<details>
<summary>My constraint uses an absolute value. What can I do?</summary>

Write `|x| <= 3` as `-3 <= x <= 3`. A constraint such as `|x| >= 3` has two separate regions and cannot be written as a linear program.

</details>
