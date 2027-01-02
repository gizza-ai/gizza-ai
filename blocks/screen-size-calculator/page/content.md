## How to use it

1. Enter the **diagonal** with its unit: `55 in`, `55"`, `55-inch`, `139 cm` or `1397 mm`.
2. Enter the **aspect ratio**, such as `16:9`, `16:10` or `19.5:9`, or the **resolution**, such as `2560x1440`. With a resolution you also get the pixel density (PPI) and the dot pitch.
3. To compare, enter the diagonal of a **second screen**, and its aspect ratio or resolution.

You do not know the diagonal? Enter the width or the height with the aspect ratio, or measure both sides and enter only those two.

## Example

A 55 inch TV with the shape 16:9:

- Width = 55 × 16 ÷ √(16² + 9²) = **47.94 in** (121.8 cm)
- Height = 55 × 9 ÷ √(16² + 9²) = **26.96 in** (68.5 cm)
- Area = **1,292.6 in²**

A 65 inch TV has **39.7% more area** and is 18.2% wider. The diagonal grows by 18.2%, and the area with its square.

A 27 inch monitor with 2560 × 1440 pixels has √(2560² + 1440²) ÷ 27 = **108.79 PPI** and a dot pitch of 25.4 ÷ 108.79 = **0.2335 mm**.

## Limits

- The result is the picture area of a flat screen, without the bezel and the stand. There is no advice on viewing distance.
- 1 inch is 2.54 cm. A number below 100 without a unit is read as inches, with a note. From 100 up, or next to a size in centimeters, a unit is required.
- Without a ratio and a resolution, 16:9 is used, with a note. For a second screen that happens only if the first one is 16:9 as well.
- The PPI assumes square pixels. If you enter a ratio and a resolution, the ratio of the resolution is used. If they differ by more than 3%, you get an error.
- If you enter a diagonal and also a width or height, they must fit within 1%. The result is calculated from the diagonal. Width and height together, without a diagonal, already give the shape, so leave the ratio and the resolution empty.
- A ratio and a resolution both have the width first. Write `9:16` or `1080x1920` for an upright screen.
- `4K` and `UHD` are read as 3840 × 2160, `1080p` and `Full HD` as 1920 × 1080 and `8K` as 7680 × 4320, with a note. `2K`, `1440p`, `QHD`, `720p`, `2160p` and `5K` are refused, because each is used for more than one resolution.
- Write one value per field, without fractions: `15.5 in` and not `15 1/2 in`. Feet and meters are not supported.
- Sizes from 0.1 to 2000 inches, 16 to 100,000 pixels per side, and one side at most 10 times the other. At most 100 characters per field.
- Results are rounded: inches to 2 decimals, centimeters to 1, with more decimals for very small screens.

## Questions

<details>
<summary>Why does the data sheet of my phone give another PPI?</summary>

The diagonal is rounded in the data sheet. A phone of 6.1 inches with 2556 × 1179 pixels gives 461.44 PPI here, and the maker says 460, because the diagonal is really a little over 6.1 inches. Displays with rounded corners are measured as a full rectangle.

</details>

<details>
<summary>Is a 21:9 monitor really 21 to 9?</summary>

Mostly not. 21:9 is a trade name. 2560 × 1080 is 64:27 (2.370:1) and 3440 × 1440 is 43:18 (2.389:1). A 34 inch monitor with 3440 × 1440 pixels is 31.36 inches wide, and not 31.25. Enter the resolution to get the exact size.

</details>

<details>
<summary>How do I find the screen size from the width?</summary>

Leave the diagonal empty and enter the width and the aspect ratio. A 16:9 screen that is 121.8 cm wide has a diagonal of 55.02 inches. Measure only the picture, not the frame.

</details>

<details>
<summary>How much bigger is a 65 inch TV than a 55 inch TV?</summary>

It has 39.7% more area and is 18.2% wider and higher. The other way round, the 55 inch TV has 28.4% less area than the 65 inch one. The percentages differ because each is a part of another screen.

</details>

<details>
<summary>Do two screens with the same diagonal have the same area?</summary>

Only if they have the same shape. The closer a screen is to a square, the more area it has: at 27 inches, 16:10 has 5.2% more area than 16:9.

</details>
