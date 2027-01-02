## How to use it

1. Write the recipe with one ingredient per line: `flour 1000 g` or `water 70%`. Use weights for everything or percentages for everything. The flour in grams and the rest in percent works too.
2. Want another size? Fill in **Make**: a dough weight (`1800 g`), dough balls (`6 x 250 g`, or `6 balls of 250 g`) or a flour weight (`500 g flour`).
3. Using a starter? Fill in its hydration, if it is not 100%, and choose how your recipe counts it.

If you leave **Make** empty, a recipe in weights keeps its size. A recipe in percentages then shows only percentages and the hydration.

## Worked example

1000 g flour, 700 g water, 20 g salt and 200 g starter with equal weights of flour and water:

- Water: 700 ÷ 1000 = 70%. Salt: 20 ÷ 1000 = 2%. Starter: 200 ÷ 1000 = 20%.
- Dough: 1920 g, or 192%.
- The starter holds 100 g flour and 100 g water. True hydration: (700 + 100) ÷ (1000 + 100) = 72.7%.

For 1500 g of this dough, divide by the sum of the percentages: 1500 ÷ 1.92 = 781 g flour. Then take 70%, 2% and 20% of that.

## Two ways to count a starter

Recipes differ here, and the weights then differ by some percent. The result says which way was used and also shows the other one.

| For 1800 g dough, 70% water, 2% salt, 20% starter | On top | Included |
|---|---|---|
| 100% is | the flour you add | all flour, with the starter |
| Water % is | the water you add | all water, with the starter |
| Flour to add | 938 g | 942 g |
| Water to add | 656 g | 628 g |
| Salt | 19 g | 21 g |
| Starter | 188 g | 209 g |
| True hydration | 72.7% | 70% |

If you write the flour in grams and the rest in percent, **Included** takes those grams as all flour, so you add less than that next to the starter. The result says how much.

The starter percentage is its full weight in both. Some books give only the flour in the starter as a percentage ("prefermented flour"). Double that for a starter at 100% hydration, and choose **Included**.

## What counts as what

The tool knows common English names, in any case, singular or plural, and compares the whole name:

- **Flour**: flour, bread flour, strong white flour, all-purpose flour, whole wheat, rye, spelt, semolina, Manitoba, 00 flour and so on. Several flours together are 100%.
- **Water**: water, also warm, cold or tap water. Water may be in ml, at 1 g per ml.
- **Starter**: starter, levain, leaven, sourdough, poolish, biga, sponge and preferment. For a biga, a sponge, a preferment or a stiff starter you must give the hydration.
- **Other ingredients**: salt, yeast, sugar, malt, seeds, nuts and so on. They get a percentage but are not in the hydration. Milk, eggs, butter and oil are not in it either, and a note tells you so.

**Any other name is an error**, because a flour or a water that is not counted makes every percentage wrong. That includes brands, typing errors and names such as *strong white*, *ice*, *coconut water* or *almond flour*. Write behind the name what it is:

- `Caputo Blue (flour) 500 g`
- `ice (water) 50 g`
- `old dough (starter) 100 g at 60%`, for a mix of flour and water
- `tofu (other) 50 g`

A mark also changes a known name: `milk 200 g (water)` counts all 200 g as water, although milk is only about 87% water. `(liquid)` means the same as `(water)`. Only behind a starter does `(liquid)` say that it is a liquid starter. A starter can have its own hydration in the line: `biga 200 g at 50%`.

If the hydration is under 30% or over 150%, a note says which lines were counted as flour and as water.

## Input that can mean two things

- **70 or 0.7**: percentages are written as `70%`. Water at `0.7%` is refused.
- **No units at all**: read as grams, as percentages if the flour is 100, or as parts if the flour is 1. A note says so. If only some numbers have a unit, it is an error.
- **1,500 g** is read as 1500 g, with a note. `1.500 g` and `1 500 g` are refused.
- **Hydration of a starter**: write the amount first, then `at` and the hydration: `starter 200 g at 100%` or `starter 30% at 100%`. In `starter 30% hydration 100%` either number can be the hydration, so it is refused.
- **Hydration 70%** works without a starter, or with **Included**. With a starter on top, write `water 70%`. Next to a line for water it is refused, because it would count twice.
- **A weight and a percentage on one line** must agree, apart from rounding. With 500 g flour, `350 g (67%)` is an error, because it is 70%. `334 g (67%)` is fine: it is 66.8%, and a note says so.

## Limits

- Cups, spoons, pieces ("2 eggs"), fractions, ranges and "to taste" are refused. Use the tool cooking-convert to turn cups and spoons into grams first.
- Totals, titles, temperatures ("water at 30 °C") and flour for dusting are refused, so leave them out.
- Several ingredients on one line are fine with commas or `|` between them, or if the whole recipe is one line such as `flour 1.5 kg water 1 kg salt 30 g`, with a unit behind every number.
- At most 50 ingredients, 5000 characters, 60 characters per name, 1000% per ingredient, 1000 pieces and 1000 kg of dough. Starter hydration from 30 to 300%.
- Weights are rounded to 1 g, to 0.1 g under 10 g and to 0.01 g under 1 g, so the rounded weights can add up to a gram more or less than the dough.
- Nothing is added for dough that sticks to the bowl, or for weight lost in the oven. Many bakers make a few percent more.
- It gives no fermentation times and no yeast amounts by temperature.

## FAQ

<details>
<summary>What is a baker's percentage?</summary>

The weight of an ingredient divided by the weight of the flour, times 100. Flour is always 100%, so the percentages add up to more than 100%. It makes recipes easy to compare and to scale.

</details>

<details>
<summary>How much flour do I need for a certain dough weight?</summary>

Divide the dough weight by the sum of the percentages. With 100% flour, 63% water, 2.8% salt and 0.2% yeast the sum is 166%. For 6 balls of 250 g that is 1500 ÷ 1.66 = 904 g flour.

</details>

<details>
<summary>Why is the true hydration not the same as my water percentage?</summary>

A starter brings its own flour and water. At 100% hydration it is half water, which is wetter than most doughs, so the whole dough is wetter than the water you add suggests. Only if water and starter have the same hydration does nothing change.

</details>

<details>
<summary>Do milk, eggs and oil count for hydration?</summary>

Not by default. Milk, eggs and butter hold some water, and oil holds none but still makes dough softer. Bakers count them in different ways, so the tool only counts what you mark with `(water)`, and then the full weight. For a closer figure, split the line: 200 g milk is about 174 g `milk (water)` and 26 g `milk solids`.

</details>

<details>
<summary>Can I use it for a recipe without flour?</summary>

No. All percentages are based on the flour. If the tool does not know the name of your flour, write `(flour)` behind it, such as `Caputo Blue (flour) 500 g`.

</details>

<details>
<summary>Can I use ounces and pounds?</summary>

Yes, also `1 lb 4 oz`. The result then shows grams and ounces or pounds next to each other. Write 1.5 lb and not 1 1/2 lb.

</details>
