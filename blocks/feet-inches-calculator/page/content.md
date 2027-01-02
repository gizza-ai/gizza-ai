## How to use it

1. Write the first length in `a`, as you read it from the tape: `5' 3 1/2"`.
2. Choose the operation.
3. Write the second length in `b`. To multiply or divide by a number, write only the number: `5`.
4. Choose the fraction to round to. The default is 1/16 inch.

The result ends with a list of how each input was read. Check it if your notation is unusual.

## Ways to write a length

| You write | It is read as |
|---|---|
| `5'3-1/2"`, `5' 3 1/2"`, `5' 3½"`, `5′ 3½″` | 5 ft 3 1/2 in |
| `5ft 3.5in`, `5 feet 3 1/2 inches` | 5 ft 3 1/2 in |
| `5-3-1/2` or `5 3 1/2`, without marks | 5 ft 3 1/2 in, with a note |
| `63 1/2"` | 63 1/2 in |
| `5.5'` | 5 ft 6 in, because it is five and a half feet |
| `1615 mm`, `161.5 cm`, `1.615 m`, `1 m 61.5 cm` | metric |
| `2 yd 1 ft` | 7 ft |

A hyphen inside a length is a separator, not a minus. A hyphen in front makes the whole length negative. A real minus sign (−) inside a length is an error, because it means a subtraction.

## What each operation gives

| Operation | Result |
|---|---|
| Add, subtract | A length, from two or three lengths |
| Multiply by a number | A length |
| Multiply two lengths | An area: sq ft, sq in, sq yd, m² |
| Multiply three lengths | A volume: cu ft, cu yd, cu in, m³ |
| Divide by a number | A length |
| Divide by a length | How many times `b` fits into `a`, the whole pieces and what is left |
| Convert | `a` in every unit |

With two lengths and a number, such as 12' 6" × 8' × 2, you get the area of two equal walls.

## Worked example

Add 5' 3 1/2" and 2' 9 3/4".

1. In inches: 5 × 12 + 3 1/2 = 63 1/2, and 2 × 12 + 9 3/4 = 33 3/4.
2. Same denominator: 63 2/4 + 33 3/4 = 96 5/4 = 97 1/4 in.
3. Back to feet: 97 1/4 ÷ 12 = 8 feet with 1 1/4 in left, so 8' 1 1/4".
4. In metric: 97.25 × 25.4 = 2470.15 mm.

## Limits

- One length per field, with at most 100 characters. Put the largest unit first, and do not mix feet or inches with metric units in one field. Different fields can have different units.
- Numbers up to 1,000,000,000, with up to 12 decimals.
- A single number without a unit is an error, except as a factor in a multiplication or as the number `b` to divide by.
- An area or a volume cannot have a negative factor.
- Only feet-and-inches results are rounded to a fraction, and halfway goes away from zero. Decimal and metric values, areas and volumes come from the exact fraction and have at least 6 significant digits.
- The foot is the international foot of 0.3048 m, not the US survey foot. There are no board feet and no material estimates.

## FAQ

<details>
<summary>Why is 5.5 feet not 5 feet 5 inches?</summary>

The digits after the point are tenths of a foot, and a foot has 12 inches. Half a foot is 6 inches, so 5.5' is 5' 6". Five feet five inches is 5.416667 in decimal feet.

</details>

<details>
<summary>Is the metric conversion exact?</summary>

Yes. Since 1959 the inch is defined as exactly 25.4 mm. The tool calculates with fractions, so 10' 4 3/8" is exactly 3159.125 mm. The sign ≈ shows that digits were left out.

</details>

<details>
<summary>What does the rounding line tell me?</summary>

It tells you how far the rounded length is from the exact one. 1000 mm is 39.3701 in, and the nearest sixteenth is 39 3/8 in, which is 0.125 mm longer. If you cut many pieces to a rounded length, that difference adds up with every piece.

</details>

<details>
<summary>How do I work out how many pieces I can cut?</summary>

Choose divide and write the length of a piece in `b`. For 12' 6" ÷ 16" you get 9 whole pieces with 6" left over. The width of the saw cut is not included, so add it to the length of a piece first.

</details>

<details>
<summary>How do I add more than three lengths?</summary>

Add the first three, then write the result in `a` and continue. If the result was rounded, there is a line with the exact inches, such as `39 47/127"`. Use that as `a`, and no rounding error is carried along.

</details>
