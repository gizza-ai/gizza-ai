## How to use it

1. Write each kind of drink on its own line: the size and the strength, such as `330 ml at 5%`.
2. Had it more than once? Put the count in front: `3 x 330 ml at 4.5%`.
3. Read the units and standard drinks at the top. For a list, the table below shows every line and the total.

The strength is the % ABV on the label. The tool never fills in a strength for you, because beers and wines differ too much.

## Worked example

A UK pint (568 ml) of strong lager at 5.2%:

- Pure alcohol: 568 × 5.2 ÷ 100 = 29.54 ml
- UK units: 29.54 ÷ 10 = 2.95 (the NHS gives the same result for this drink)
- Grams: 29.54 × 0.789 = 23.3 g
- US standard drinks: 29.54 ÷ 17.74 = 1.66
- Australian standard drinks: 23.3 ÷ 10 = 2.33
- Energy from the alcohol: 23.3 × 7 = 163 kcal

## What one unit or standard drink is

| Measure | Pure alcohol | Example of one |
|---|---|---|
| UK unit | 10 ml, about 8 g | 25 ml of spirits at 40% |
| US standard drink | 0.6 US fl oz (17.74 ml), 14 g | 12 US fl oz of beer at 5% |
| Australian standard drink | 10 g, about 12.7 ml | 100 ml of wine at 12.7% |

Sources: NHS, "Calculating alcohol units"; NIAAA, "What is a standard drink?"; the formula for Australian labels, litres × ABV % × 0.789.

## Sizes you can write

| Size | Meaning |
|---|---|
| `330 ml`, `33 cl`, `0.33 L`, `12 US fl oz`, `20 UK fl oz` | The amount, from 1 ml to 100 litres |
| `UK pint`, `US pint`, `half pint` | 568 ml, 473 ml, half of it |
| `single`, `double` | UK spirit measures: 25 ml, 50 ml |
| `US shot` | 1.5 US fl oz (44.36 ml) |
| `small`, `standard` or `large glass of wine` | UK sizes: 125, 175, 250 ml |
| `bottle of wine` | 750 ml. For a small or large bottle, write the ml |

Common cans are 330 ml, 440 ml and 500 ml. Write the ml, because "a can" has no fixed size. Words such as `beer`, `wine`, `can` or `bottle` are fine and do not change the result. Other names go in front: `Guinness: 568 ml at 4.2%`. Without the colon this works too, unless the name has a number in it: write `Heineken 0.0: 330 ml at 0%`.

You can paste a table with `|` between the cells if the sizes and strengths have their units (`| Beer | 330 ml | 5% |`). A first line such as `My drinks tonight:` is taken as a heading.

## Input that can mean two things

- **Pint** without a country gives two results, one for UK and one for US pints. Write `UK pint` or `US pint`, or choose the country. In Australia pints differ, so write the ml there.
- **fl oz** and **oz** mean US fluid ounces, unless you write `UK fl oz` or choose the UK or Australia.
- **0.05** without a % sign is an error. Write `5%`. `0.05%` is read as 0.05%, with a note.
- **Proof** is US proof, twice the % ABV: `80 proof` is 40%. If you choose the UK or Australia, proof is an error.
- **Shot** needs a size, `US shot`, or the country US.
- **20 pint** is an error, because 20 fl oz is the size of one UK pint. Write `20 pints` or `20 x pint` for the count. The same goes for 8 and more in front of `pint`, and for 25 and more in front of another named size, such as `750 bottle of wine`.
- **3,330 ml**, **1.500 ml**, **2,50 cl** and **1 500 ml** are errors, because the comma, point or space can have two meanings. `5,2%`, `1,5 L`, `37,5 cl` and `0,33 L` are fine.
- **Small, standard and large** are sizes of a glass of wine, and **single** and **double** of spirits. With a bottle or a can, such as `large bottle of wine`, they are an error.
- **Single, double and glasses of wine** have UK sizes. If you choose the US or Australia, write the size instead.

## Limits

- 1 to 30 lines, at most 200 characters per line and 5000 in total. Counts are whole numbers from 1 to 1000.
- Strength from 0 to 96% ABV. Strength by weight, ranges such as `4-5%`, fractions such as `1/2`, degrees and text in brackets are errors.
- Names have at most 40 characters. A number in a name is only shown, and a name that looks like an amount, such as `2 pints:`, or begins with a number up to 1000, is an error.
- The calories are those of the alcohol only. Sugar, mixers and the rest of a beer or wine come on top.
- Amounts are rounded to 2 decimals. The total is added up before rounding, so it can differ a little from the sum of the rows.
- The tool does not work out blood alcohol, whether someone is fit to drive, or what amount is safe.

## FAQ

<details>
<summary>How do I work out alcohol units myself?</summary>

Multiply the size in ml by the % ABV and divide by 1000. A 175 ml glass of wine at 13% has 175 × 13 ÷ 1000 = 2.28 UK units. For a litre, the % ABV is the number of units: a litre of vodka at 40% has 40 units.

</details>

<details>
<summary>How many units are in a bottle of wine?</summary>

A 750 ml bottle at 13.5% has 10.13 UK units. That is 5.71 US standard drinks or 7.99 Australian standard drinks.

</details>

<details>
<summary>Is a UK unit the same as a standard drink?</summary>

No. A UK unit is 8 g of alcohol, an Australian standard drink is 10 g and a US standard drink is 14 g. One US standard drink is 1.77 UK units.

</details>

<details>
<summary>Why is the number on my label a little different?</summary>

Labels are usually rounded, often to one decimal. The strength on a label can also be a rounded value. Some calculators use 8 g per UK unit instead of 10 ml, which gives about 1% less.

</details>

<details>
<summary>Can I use this to see if I can drive?</summary>

No. Units tell you how much alcohol is in the glass, not how much is in your blood. That depends on your body, time, food and more, and this tool does not estimate it.

</details>
