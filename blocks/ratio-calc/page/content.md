## What to type

| You want | Ratio | Other field | Result |
|---|---|---|---|
| Lowest terms | `1920:1080` | | 16:9 |
| Three or more terms | `4:6:8` | | 2:3:4 |
| Decimals or fractions | `1.5:2`, `3/4:1/2` | | 3:4, 3:2 |
| Solve for an unknown | `3:4 = 9:x` | | x = 12 |
| Two unknowns, three terms | `1:2:3 = x:8:y` | | x = 4, y = 12 |
| Compare two ratios | `4:9 = 12:28` | | not equal |
| Split an amount | `2:3` | Amount: `120` | 48 and 72 |
| Scale to a known value | `16:9` | Scale to `1080`, term `2` | 1920:1080 |

You can also write `3 to 4`, `16x9`, `3/4` or `3 is to 4 as 9 is to x`. The unknown is one letter or `?`, in any place.

### Example

`2:3` with the amount `120` gives **48** and **72**. There are 2 + 3 = 5 parts, one part is 120 ÷ 5 = 24, and 2 × 24 = 48, 3 × 24 = 72.

For a single ratio you also see the forms 1:n and n:1 and each term as a percentage of the total.

## How your input is read

The result shows the ratio as it was read, and a note tells you when a sign could mean something else:

- `3/4` alone is the ratio 3 to 4. In `3/4:1/2` the slash makes a fraction, because `:` is the ratio sign.
- `x` between two numbers is the ratio sign, as in `16x9`. Alone, it is the unknown.
- `1.500` is a decimal, not 1500.

Some input has two common meanings and is not accepted until you make it clear:

- `1,500`: write `1500` or `1.5`. Commas are accepted only where they must be thousands separators, as in `1,234,567`.
- `1 in 4` or `3 out of 4`: this is a part of a whole. As parts, 1 in 4 is `1:3`; part to whole, it is `1:4`.
- `1/2/3`: write `1:2:3` or `1/2:3`.
- `3-4`: write `3:4`, or `3:-4` for a negative term.
- `x:4 = 9:x`: the same letter in two places needs a square root, which this calculator does not do.

## Splitting money

Set the decimals to 2, or type a currency sign (which sets 2 decimals, 0 for ¥, ₩ and ¢, and 8 for ₿), and the shares are rounded so that they still add up to the amount. $100 split 1:1:1 is 33.34, 33.33 and 33.33. Every share is first rounded down; the cents that are left go to the shares with the largest remainders, and to the first terms if the remainders are equal.

## Limits

- 2 to 20 terms and 2,000 characters.
- Each number can have 40 digits, also above and below a fraction bar.
- Shares can have 0 to 10 decimals. The amount must not have more decimals than the shares.
- Calculations are exact. Only decimals marked with ≈ are rounded: percentages to 6 significant digits, other values to 12.
- Leave out units and percent signs. Convert all terms to the same unit first. Currency signs work in the amount fields, not in the ratio.
- Splitting and scaling need a single ratio, not a proportion. A split needs terms that are not a mix of positive and negative.

## FAQ

<details>
<summary>How do I solve a proportion?</summary>

Cross products are equal. In 3:4 = 9:x this means 3 × x = 4 × 9, so x = 36 ÷ 3 = 12. The steps show this for your own numbers.

</details>

<details>
<summary>How do I simplify a ratio with decimals or fractions?</summary>

Multiply every term by the same number until all are whole, then divide by the greatest common divisor. For 3/4:1/2, multiply by 4 to get 3:2.

</details>

<details>
<summary>I know one share. How do I find the others and the total?</summary>

Use the scale field instead of the amount. If two people share in the ratio 3:5 and the second gets 45, scale term 2 to 45: the shares are 27 and 45, and the total is 72.

</details>

<details>
<summary>What do 1:n and n:1 mean?</summary>

They are the same ratio with the first or the last term equal to 1. For 1920:1080 they are 1:0.5625 and 1.777…:1. The second form is also a unit rate: 455 miles on 14 gallons is 32.5:1, so 32.5 miles per gallon.

</details>

<details>
<summary>Can a term be zero or negative?</summary>

Yes, but not all terms can be zero. 0:5 is 0:1 in lowest terms, and it has no form 1:n. Minus signs cancel if every term has one: -4:-6 is 2:3. With mixed signs there are no percentages of the total.

</details>

<details>
<summary>Why do the percentages not add up to exactly 100?</summary>

Percentages marked with ≈ are rounded one by one. 1:1:1 shows 33.3333% three times. For amounts that must add up, use the split with decimals.

</details>
