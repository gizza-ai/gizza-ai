## How to mix colors

Write one color per line, or put commas between them, and add a percentage to each. The result follows the rules of the CSS function `color-mix()`, so it is the color that browsers show for the CSS line.

For example, `#3498db 30%` and `#e74c3c 70%`, mixed in OKLab, give:

```
HEX    #c27074
RGB    rgb(194 112 116)
HSL    hsl(356.95 40.49% 60.09%)
OKLCH  oklch(63.74% 0.1044 17.19)
CSS    color-mix(in oklab, #3498db 30%, #e74c3c 70%)
```

You can use 2 to 16 colors, in at most 2000 characters: hex codes, CSS names, `transparent`, `rgb()`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`, and `color()` with `srgb`, `srgb-linear` or `display-p3`. Components can be `none`. `calc()`, `var()`, `currentcolor` and a `color-mix()` inside of another are not read.

## Percentages and ratios

| You write | You get |
| --- | --- |
| `red, blue` | 50% each |
| `red 30%, blue` | 30% and 70%: colors without a share divide the rest equally |
| `red 80%, blue 40%` | More than 100%, so scaled to 66.67% and 33.33% |
| `red 30%, blue 30%` | Less than 100%: a 50:50 mix with alpha 0.6, as in CSS |
| `red 2, blue 1` | Numbers without % are parts, from 0 to 1000 each: 66.67% and 33.33% |

Use either percentages or parts, not both. Write decimals with a point (`33.3%`), and hex colors that have only digits with a `#` (`#808080`).

## Which color space to choose

The same two colors give a different mix in each space. Blue and yellow, 50% each:

| Space | Mix | How it mixes |
| --- | --- | --- |
| OKLab | `#6cabc7` | Even steps to the eye. The default in CSS. |
| CIE Lab | `#c189ac` | An older model with the same aim |
| sRGB | `#808080` | The average of the RGB values |
| Linear sRGB | `#bcbcbc` | The average of the light |
| OKLCH | `#00bdb0` | Moves the hue around the color circle, so the mix stays vivid |
| CIE LCH | `#ff607a` | The same, with the older model |
| HSL and HWB | `#00ff80` | The same, on the color circle of HSL |

The spaces with a hue take the shorter way around the circle. A gray has no hue, so it does not change the hue of the other color. With three or more colors the order matters in these spaces: the first two are mixed, then the third is added, and so on.

## FAQ

<details>
<summary>Why do blue and yellow not make green?</summary>

Paint absorbs light, and a screen gives light. How two paints mix depends on their pigments, which a hex code does not tell, so there is no single right answer. This tool mixes screen colors and does not imitate paint.

</details>

<details>
<summary>Why do red and green not make yellow?</summary>

Two lamps add their light, so red and green light together are yellow. A mix is an average: half of the red and half of the green. In linear sRGB, `red` and `lime` give the darker yellow `#bcbc00`.

</details>

<details>
<summary>Why is my mix partly transparent?</summary>

The percentages add up to less than 100%. In CSS the missing part makes the color transparent: 30% and 30% give alpha 0.6. Let them add up to 100%, leave one out, or write the numbers without % signs.

A transparent color in the mix also lowers the alpha. It does not make the mix darker, because each color counts by its alpha.

</details>

<details>
<summary>What does "outside of sRGB" mean?</summary>

Some mixes are more vivid than a hex code can say, mostly in OKLCH and LCH. The hex, RGB and HSL codes are then the closest color that fits, found by the gamut mapping method of CSS Color 4: it lowers the chroma and changes lightness and hue very little. The OKLCH code is the exact mix. Browsers may cut off each channel instead; the note shows that color if it is different.

</details>

<details>
<summary>How do I get the steps between two colors?</summary>

Enter two colors and a number of steps from 2 to 32. You get that many evenly spaced colors, with both ends included. The percentage next to each is the share of the second color. The shares of the mix do not change the steps.

</details>

<details>
<summary>Why is the CSS for three colors nested?</summary>

A newer draft of CSS allows more than two colors in one `color-mix()`, but Chrome did not take that when this tool was made. One `color-mix()` inside of another gives the same color.

</details>

<details>
<summary>Why does another converter give a slightly different HSL code for my hex?</summary>

The HSL and OKLCH codes here come from the mix before it is rounded to a hex code.

</details>
