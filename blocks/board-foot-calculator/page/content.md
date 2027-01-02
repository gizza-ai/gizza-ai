## How to use it

1. Enter a board as **thickness x width x length**. `2x4x8` is 2 in × 4 in × 8 ft. For a list, put each board on its own line.
2. Write a quantity as `10 pcs 1x6x8`, or as `1x6x8 x10` with a space before the last x and none after it.
3. Optional: enter the **price per board foot**, and a percentage of **extra wood for waste**.

| You have | Write |
|---|---|
| Softwood, length in feet | `2x4x8` |
| Length in inches | `1x6x96 in` or `1x6x96"` |
| Feet and inches | `2x4x8'6"` |
| Hardwood in quarters | `8/4 x 7 in x 96 in` |
| Fractions | `1 1/2 x 3 1/2 x 8` |
| Metric sizes | `19 mm x 140 mm x 2.4 m` |
| Linear feet | `100 lf of 1x6` |

In the result, bf means board feet and m³ cubic metres.

## Formula and example

Board feet = thickness (in) × width (in) × length (ft) ÷ 12. With the length in inches, divide by 144 instead.

Ten boards of 2 in × 4 in × 8 ft at $4.50 per board foot:

- One board: 2 × 4 × 8 ÷ 12 = 5.333 board feet
- Ten boards: **53.33 board feet**
- Cost: 53.33 × $4.50 = **$240.00**
- Volume: 53.33 × 0.002359737 = 0.1259 m³

One board foot is 144 cubic inches, or 2359.737 cm³. One cubic metre is 423.776 board feet.

## Board feet in common sizes

| Size | 8 ft | 10 ft | 12 ft | 16 ft |
|---|---|---|---|---|
| 1 × 4 | 2.667 | 3.333 | 4 | 5.333 |
| 1 × 6 | 4 | 5 | 6 | 8 |
| 1 × 8 | 5.333 | 6.667 | 8 | 10.67 |
| 2 × 4 | 5.333 | 6.667 | 8 | 10.67 |
| 2 × 6 | 8 | 10 | 12 | 16 |
| 2 × 8 | 10.67 | 13.33 | 16 | 21.33 |
| 2 × 12 | 16 | 20 | 24 | 32 |
| 4 × 4 | 10.67 | 13.33 | 16 | 21.33 |

## Limits

- Without a unit, thickness (up to 12) and width (up to 24) are inches, and length (up to 24) is feet. A longer length without a unit is refused, because `2x4x96` is probably in inches: write `96 in` or `8 ft`.
- With mm or cm, write a unit after every size. `19 x 140 x 2400 mm` is refused.
- `1x6x8x10` and `10 1x6x8` are refused, because it is not clear which number is the quantity.
- Quarters from `4/4` to `24/4` are a thickness in quarter inches.
- Linear feet are a total, so they cannot have a quantity.
- Headings, wood names, tables and commas between sizes are not read. Write 2400 and not 2,400.
- Thickness from 1 mm to 24 in, width from 1 mm to 60 in, length from 1 in to 100 ft, or 100,000 linear feet. Quantity from 1 to 100,000. At most 500 boards in a list, 200 characters for one board and 20,000 in all.
- The price is for one board foot, from 0.01 to 10,000. Divide a price for 1000 board feet (MBF) by 1000.
- Waste is 0, or 1% to 100% more wood. Without a number, nothing is added.
- Results have 4 digits, or 2 decimals from 100 up. They are rounded only when they are shown.
- Not for logs (Doyle or Scribner rule), hardwood grading and its rounding, plywood sheets or weight.

## Questions

<details>
<summary>Should I use 2 × 4 or 1.5 × 3.5 inches?</summary>

Yards sell and bill softwood by its nominal size, so use 2 × 4 to check a price. A planed 2 × 4 is really 1.5 × 3.5 inches, so use that for the real amount of wood. The calculator uses the numbers that you enter. For common softwood sizes, a note gives the total for the other size too.

</details>

<details>
<summary>How do I convert linear feet to board feet?</summary>

Multiply the linear feet by thickness and width in inches, and divide by 12. 100 linear feet of 1 × 6 are 100 × 1 × 6 ÷ 12 = 50 board feet. Enter it as `100 lf of 1x6`.

</details>

<details>
<summary>What do 4/4, 5/4 and 8/4 mean?</summary>

They are the rough thickness of hardwood in quarter inches: 4/4 is 1 inch, 5/4 is 1.25 inches and 8/4 is 2 inches. Planed boards are thinner, but are usually sold by the rough thickness.

</details>

<details>
<summary>How are boards thinner than 1 inch calculated?</summary>

With their real thickness. Some yards bill them as 1 inch thick, so a note gives that total too. For planed softwood such as 3/4 × 5 1/2, the note gives the nominal size, 1 × 6.

</details>

<details>
<summary>How much extra wood should I buy for waste?</summary>

That depends on your cutting plan and on the defects in the wood, so the calculator adds nothing by itself. If you enter 10, it adds 10% to the board feet and the cost, and also shows the result without waste.

</details>
