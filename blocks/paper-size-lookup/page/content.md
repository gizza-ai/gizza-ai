## How to use it

- **From a name to a size:** enter `A4`, `B5`, `C4`, `DL`, `Letter`, `Legal`, `Tabloid` or `Ledger`. `DIN A4` and `US Letter` work too. Add `landscape` to turn the sheet: `A4 landscape`.
- **From a size to a name:** enter width x height with a unit: `210 x 297 mm`, `8.5 x 11 in`, `595 x 842 pt` or `2480 x 3508 px`. You get the nearest named size and the difference.
- **DPI:** the number of pixels per inch. 300 is usual for print. Leave it empty for 300. For a size in pixels, an empty DPI gives a list of what those pixels are at 72, 96, 150, 200, 300 and 600 DPI.

## Worked example

A4 is 210 × 297 mm. An inch is 25.4 mm, so A4 is 210 ÷ 25.4 = 8.27 in wide and 297 ÷ 25.4 = 11.69 in high. At 300 DPI that is 210 ÷ 25.4 × 300 = 2480 pixels by 297 ÷ 25.4 × 300 = 3508 pixels.

The other way round, 182 × 257 mm is not one of the sizes here. The nearest is B5 (176 × 250 mm): 182 × 257 mm is 6 mm wider and 7 mm taller.

## A sizes (ISO 216)

| Size | mm | Inches | Pixels at 300 DPI |
|---|---|---|---|
| A0 | 841 × 1189 | 33.11 × 46.81 | 9933 × 14043 |
| A1 | 594 × 841 | 23.39 × 33.11 | 7016 × 9933 |
| A2 | 420 × 594 | 16.54 × 23.39 | 4961 × 7016 |
| A3 | 297 × 420 | 11.69 × 16.54 | 3508 × 4961 |
| A4 | 210 × 297 | 8.27 × 11.69 | 2480 × 3508 |
| A5 | 148 × 210 | 5.83 × 8.27 | 1748 × 2480 |
| A6 | 105 × 148 | 4.13 × 5.83 | 1240 × 1748 |
| A7 | 74 × 105 | 2.91 × 4.13 | 874 × 1240 |
| A8 | 52 × 74 | 2.05 × 2.91 | 614 × 874 |
| A9 | 37 × 52 | 1.46 × 2.05 | 437 × 614 |
| A10 | 26 × 37 | 1.02 × 1.46 | 307 × 437 |

## B sizes (ISO 216)

These are the ISO sizes. The JIS B sizes that are used in Japan are larger.

| Size | mm | Inches | Pixels at 300 DPI |
|---|---|---|---|
| B0 | 1000 × 1414 | 39.37 × 55.67 | 11811 × 16701 |
| B1 | 707 × 1000 | 27.83 × 39.37 | 8350 × 11811 |
| B2 | 500 × 707 | 19.69 × 27.83 | 5906 × 8350 |
| B3 | 353 × 500 | 13.9 × 19.69 | 4169 × 5906 |
| B4 | 250 × 353 | 9.84 × 13.9 | 2953 × 4169 |
| B5 | 176 × 250 | 6.93 × 9.84 | 2079 × 2953 |
| B6 | 125 × 176 | 4.92 × 6.93 | 1476 × 2079 |
| B7 | 88 × 125 | 3.46 × 4.92 | 1039 × 1476 |
| B8 | 62 × 88 | 2.44 × 3.46 | 732 × 1039 |
| B9 | 44 × 62 | 1.73 × 2.44 | 520 × 732 |
| B10 | 31 × 44 | 1.22 × 1.73 | 366 × 520 |

## C sizes and DL, for envelopes (ISO 269)

A C4 envelope holds a flat A4 sheet, C5 a flat A5 sheet, and so on. DL holds an A4 sheet that is folded in three.

| Size | mm | Inches | Pixels at 300 DPI |
|---|---|---|---|
| C0 | 917 × 1297 | 36.1 × 51.06 | 10831 × 15319 |
| C1 | 648 × 917 | 25.51 × 36.1 | 7654 × 10831 |
| C2 | 458 × 648 | 18.03 × 25.51 | 5409 × 7654 |
| C3 | 324 × 458 | 12.76 × 18.03 | 3827 × 5409 |
| C4 | 229 × 324 | 9.02 × 12.76 | 2705 × 3827 |
| C5 | 162 × 229 | 6.38 × 9.02 | 1913 × 2705 |
| C6 | 114 × 162 | 4.49 × 6.38 | 1346 × 1913 |
| C7 | 81 × 114 | 3.19 × 4.49 | 957 × 1346 |
| C8 | 57 × 81 | 2.24 × 3.19 | 673 × 957 |
| C9 | 40 × 57 | 1.57 × 2.24 | 472 × 673 |
| C10 | 28 × 40 | 1.1 × 1.57 | 331 × 472 |
| DL | 110 × 220 | 4.33 × 8.66 | 1299 × 2598 |

## North American sizes

| Size | mm | Inches | Pixels at 300 DPI |
|---|---|---|---|
| Letter | 215.9 × 279.4 | 8.5 × 11 | 2550 × 3300 |
| Legal | 215.9 × 355.6 | 8.5 × 14 | 2550 × 4200 |
| Tabloid/Ledger | 279.4 × 431.8 | 11 × 17 | 3300 × 5100 |

## How the numbers are worked out

- **ISO sizes:** A0 is 841 × 1189 mm, B0 is 1000 × 1414 mm and C0 is 917 × 1297 mm. Each next size halves the longer side and rounds down to a whole millimeter. The result agrees with the [table by Markus Kuhn](https://www.cl.cam.ac.uk/~mgk25/iso-paper.html).
- **Pixels** = mm ÷ 25.4 × DPI, rounded to a whole pixel. Some programs round down, so a file can be one pixel smaller.
- **Points** = mm ÷ 25.4 × 72, rounded to a whole point, with the unrounded value next to it. PDF files use points.
- **Aspect ratio** = long side ÷ short side. It is about 1.414 for the A, B and C sizes.
- **Nearest size:** the one with the smallest sum of both differences in mm. Three names are listed if yours is not a named size.
- **Rounded** means that your numbers are the named size after rounding, and at most 0.5% off. For pixels and points, one off is enough, if that is at most 2%. So `9 x 11 in` is not taken for Letter.
- **Tolerance:** for A and B sizes, ISO 216 allows 1.5 mm for sides up to 150 mm, 2 mm up to 600 mm and 3 mm above that. A size within it gets a remark.

## What you can enter

- **One size at a time**, at most 200 characters.
- **Units:** mm, cm, m, in (or `"`), pt and px. Each side can be 10 mm to 5000 mm, or 10 to 200000 whole pixels. The DPI can be 1 to 10000.
- **Fractions** for inches: `8 1/2 x 11` or `8½ x 11`.
- **No unit:** `8.5x11` is read as inches and `210x297` as mm, because only that gives a named size. A note says so. `74x105` is refused, because it is A7 in mm and A10 in points.
- **Width comes first.** `11 x 8.5 in` is Letter in landscape: the same sheet, turned.
- **Commas and points:** `1,189 mm` is read as 1189, because 1.189 mm is not a possible size. A note says so.

**Not included:** JIS B, Executive, photo sizes, RA and SRA, 2A0 and 4A0, margins and bleed.

## Questions

<details>
<summary>How many pixels is A4?</summary>

That depends on the DPI. A4 is 595 × 842 pixels at 72 DPI, 794 × 1123 at 96, 1240 × 1754 at 150, 2480 × 3508 at 300 and 4961 × 7016 at 600. For print, 300 is a common choice.

</details>

<details>
<summary>What is the difference between A4 and Letter?</summary>

A4 is 210 × 297 mm and Letter is 215.9 × 279.4 mm (8.5 × 11 in). Letter is 5.9 mm wider and 17.6 mm shorter. A page made for one of them needs scaling or other margins on the other.

</details>

<details>
<summary>Is B5 the same everywhere?</summary>

No. ISO B5 is 176 × 250 mm, and that is the size given here. In Japan, B5 usually means JIS B5, which is larger. The A sizes are the same in both standards.

</details>

<details>
<summary>Are Tabloid and Ledger the same?</summary>

They are the same sheet of 11 × 17 in. Ledger is often given with the long side first, as 17 × 11 in. Enter `Ledger landscape` for that order.

</details>

<details>
<summary>Which paper size is my image?</summary>

Enter its size in pixels, such as `2480 x 3508 px`. Without a DPI there is more than one answer: those pixels are A4 at 300 DPI and A2 at 150 DPI. Enter the DPI to get one answer.

</details>
