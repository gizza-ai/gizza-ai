## How to use it

1. Write the target weight with its unit: `100 kg` or `225 lb`. It is the total, so the bar is part of it.
2. Is your bar not 20 kg or 45 lb? Fill in its weight. Do the same for heavy collars.
3. Not every plate around? List the ones you have, such as `25, 20, 10, 5, 2.5 kg`. With a few pairs at home, put the number of pairs in front: `2x20, 1x10, 2x5 kg`.
4. Load both sides as shown, the heaviest plate first.

To add up a loaded bar, leave the target empty (or write `none`) and write the plates on **one** side, such as `25, 15 kg` or `45 + 25 + 10 lb`.

## Worked example

100 kg on a 20 kg bar with two competition collars of 2.5 kg:

- Without bar and collars: 100 − 20 − 2 × 2.5 = 75 kg of plates
- On each side: 75 ÷ 2 = 37.5 kg
- Fewest plates: 25 + 10 + 2.5 kg

Without the collars it is 40 kg on each side: 25 + 15 kg.

## Common weights

| Weight | Bar | Each side |
|---|---|---|
| 60 kg | 20 kg | 20 kg |
| 100 kg | 20 kg | 25 + 15 kg |
| 140 kg | 20 kg | 25 + 25 + 10 kg |
| 135 lb | 45 lb | 45 lb |
| 185 lb | 45 lb | 45 + 25 lb |
| 225 lb | 45 lb | 45 + 45 lb |
| 315 lb | 45 lb | 45 + 45 + 45 lb |

## What is used if you leave a field empty

| Field | For kg | For lb |
|---|---|---|
| Bar | 20 kg | 45 lb |
| Collars | none | none |
| Plates, any number of each | 25, 20, 15, 10, 5, 2.5, 1.25 | 45, 35, 25, 10, 5, 2.5 |

Olympic bars weigh 20 kg (men) and 15 kg (women), and competition collars up to 2.5 kg each. Light spring clips are usually left out.

## Input that can mean two things

- **A number without a unit** takes the unit of the bar. If the bar has none, it takes that of the other fields, and otherwise kg. A note tells you so.
- **225 on a kg bar** is an error, because it is a usual weight in lb. The same goes for 135, 185 and everything over 200. Write `225 lb` or `225 kg`.
- **Two plates** is gym talk for 100 kg, or 225 lb if your bar or another field is in lb. You can write one plate to ten plates, without collars and on a 20 kg or 45 lb bar. A note says which weight was used.
- **2x20** is two plates of 20 on one side, or two pairs in the list of plates you have. `20x2` is an error, unless a unit or a decimal makes it clear: `20 kg x 2`.
- **2,5** is an error in a list with commas: it can be 2.5 or the plates 2 and 5. With semicolons, `20; 2,5; 1,25 kg` works, with a note.
- **Collars over 2.5 kg** need `each`, such as `3 kg each`, because the number may be for the pair.
- **45, 35 or 55 on a kg bar**, or 20 and 15 on a lb bar, need a unit.
- **1.000 kg** and **1 000 kg** are errors. Write `1000 kg`. `1,015 lb` is read as 1015 lb, with a note.

## Limits

- Target up to 1000 kg or 2200 lb, bar up to 100 kg or 220 lb, collars up to 10 kg or 22 lb each.
- At most 15 different plates of 0.1 to 100 kg or 0.1 to 220 lb, 100 pairs of a size and 500 characters per list. All weights have at most 3 decimals.
- All plates in a list have the same unit. The target and the bar may have another one. If the target and the plates differ, fill in the bar too.
- Both sides get the same plates, so an odd single plate is not used.
- The tool does not check if the plates fit on the sleeve, and real plates can be a little lighter or heavier than their label.
- It makes no training plans and does not estimate a one-rep max.

## FAQ

<details>
<summary>How do I work out the plates per side myself?</summary>

Take the bar and the collars off the target and divide by two. For 225 lb on a 45 lb bar that is (225 − 45) ÷ 2 = 90 lb, so two plates of 45 lb on each side.

</details>

<details>
<summary>Why does it say 25 + 15 and not 20 + 20?</summary>

Both are 40 kg with two plates. If two loadings need the same number of plates, the tool shows the one with the heaviest plate. To get 20 + 20, leave 25 or 15 out of the list of plates.

</details>

<details>
<summary>Why can my weight not be loaded?</summary>

Plates come in pairs, so the smallest step is twice your smallest plate: 2.5 kg with 1.25 kg plates. 101 kg is in between, so you see 100 kg and 102.5 kg. With a limited set, the steps can be larger.

</details>

<details>
<summary>Can I use lb plates on a kg bar?</summary>

Yes. Write the units: bar `20 kg`, plates `45, 35, 25, 10, 5, 2.5 lb`. The total is shown in both units, with 1 lb = 0.45359237 kg. A pair of 45 lb plates on a 20 kg bar is 60.82 kg.

</details>

<details>
<summary>Does it always find the fewest plates?</summary>

Yes. It looks at all combinations. Starting with the heaviest plate can fail with a small set: for 60 kg with one pair of 15 and two pairs of 10 kg, the answer is 10 + 10, not 15 and then nothing that fits.

</details>
