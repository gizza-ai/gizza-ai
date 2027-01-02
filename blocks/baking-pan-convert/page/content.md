## How to use it

1. Write the pan in the recipe: `9x13 in`, `9 in round`, `8 in square` or `23 cm round`. A round pan is named by its diameter.
2. Write your own pan in the same way. For several pans of one size, put the number in front: `two 9 in rounds`.
3. Paste the ingredient list if you want the new amounts, one ingredient per line with the amount first.
4. Multiply every amount by the factor, or copy the new list.

Do you know how deep both pans are? Add it: `9 in round, 2 in deep` or `9x13x2 in`. The recipe is then scaled by volume.

## Worked example

A recipe for an 8 in round pan, and you have a 10 in round pan:

- Recipe pan: π × 8² ÷ 4 = 50.27 sq in
- Your pan: π × 10² ÷ 4 = 78.54 sq in
- Factor: 78.54 ÷ 50.27 = 1.5625, so about 1 1/2 times the recipe

The pan is only 1.25 times as wide, but 200 g of flour becomes 313 g. Comparing the diameters instead of the areas is the usual mistake.

## Common changes

| Recipe pan | Your pan | Areas in sq in | Multiply by |
|---|---|---|---|
| 9 in round | 8 in square | 63.6 and 64 | 1.006, use as is |
| 8 in round | 9 in round | 50.3 and 63.6 | 1.27 |
| 8 in round | 10 in round | 50.3 and 78.5 | 1.56 |
| 9 × 13 in | 8 × 8 in | 117 and 64 | 0.547 |
| 9 × 13 in | two 9 in rounds | 117 and 127.2 | 1.087 |
| 20 cm round | 23 cm round | 48.7 and 64.4 | 1.32 |

## Input that can mean two things

- **A size without a unit** is read as inches, with a note. From 20 up it is probably cm, so you get an error that asks for the unit. The same happens if the other pan is in cm or mm.
- **9 in** alone is an error, because it can be round or square. `9 in springform` is taken as round, with a note.
- **9x2 in round** is read as 9 in across and 2 in deep, and **2 x 9 in round** as two pans. A note tells you. `6 x 4 in round` is an error, because it can be six small pans.
- **2 x 9 x 13 in** is an error: write `two 9x13 in pans` or `9x13 in, 2 in deep`.
- **9 in rounds** is an error, because the number of pans is missing.
- **9 in (23 cm) round** has two sizes. Write one of them.

## The ingredient list

- Only a number at the start of a line is scaled: `2`, `0.75`, `1/2`, `1 1/2`, `½` or `1½`. A dash, bullet or checkbox in front is fine.
- Other lines come back unchanged and marked with the reason: no number at the start, a range such as `1-2 cups`, two amounts in one line such as `1 lb 4 oz`, a size, a time or a temperature.
- `1,500 g` is not scaled, because it can be 1500 or 1.5. Write `1500 g`. `1,5 dl` is read as 1.5, with a remark.
- Numbers in brackets stay as they were: `1 cup (240 ml)` gets a new number of cups, and the 240 is for the old amount.
- New amounts have 3 digits, and are whole numbers from 100. Cups and spoons also show a near fraction, if there is one within 5%.

## Limits

- Round, square and rectangular pans of 1 to 40 in (2.54 to 101.6 cm), 0.5 to 6 in (1.27 to 15.24 cm) deep, and at most twelve of one size. Up to four can be written in digits, more as a word: `six 4 in rounds`.
- Bundt, loaf, muffin, pie, tart and oval pans are not covered, because their size does not give their volume.
- Sides are taken as straight and corners as square. Measure inside the rim.
- At most 100 characters for a pan, and 200 lines, 20,000 characters and amounts up to 1,000,000 in the list.
- Baking times and oven temperatures are not calculated.

## FAQ

<details>
<summary>By area or by volume: what is the difference?</summary>

By area, the batter is as deep as in the recipe, so the cake is as high as before. By volume, your pan gets as full as the recipe pan, so a deeper pan gives a higher cake. Volume is used only if you give both depths. Leave them out to scale by area.

</details>

<details>
<summary>What do I do with 2.17 eggs?</summary>

Beat an egg and use a part of it. A large egg without its shell is about 50 g, so 0.17 egg is about 9 g. For a small difference, many cakes also work with 2 eggs, but the tool leaves that choice to you.

</details>

<details>
<summary>Does the baking time change too?</summary>

It can, and it is not calculated here. It depends on the depth of the batter, the pan and the oven, not only on the area. Start checking early with a skewer.

</details>

<details>
<summary>When can I use the recipe without changes?</summary>

If the factor is within 5% of 1, the tool says to use the recipe as it is. A 9 in round and an 8 in square pan differ by only 0.6%.

</details>

<details>
<summary>Can I go from inches to cm?</summary>

Yes. Write the unit for both pans, such as `9 in round` and `20 cm square`. One inch is exactly 2.54 cm.

</details>
