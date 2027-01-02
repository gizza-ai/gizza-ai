## How to use it

1. Write each offer on its own line: a size and a price, such as `500 g for 2.49`.
2. Add a name if you like, with a colon: `Brand A: 500 g for 2.49`.
3. Read the best price at the top. The table below it ranks all offers.

The column "Best is cheaper by" tells you how much lower the best unit price is than the price in that row.

## Worked example

A bag of 500 g costs 2.49 and a bag of 750 g costs 3.29.

- 500 g: 2.49 ÷ 5 = 0.498 per 100 g
- 750 g: 3.29 ÷ 7.5 = 0.4387 per 100 g
- Difference: (0.498 − 0.43867) ÷ 0.498 = 11.9%

The 750 g bag is 11.9% cheaper for the same amount.

## What you can enter

| Kind of offer | Examples |
|---|---|
| Size and price, in either order | `500 g for 2.49`, `2.49 for 500 g`, `500g - 2.49`, `500 g @ 2.49` |
| Several packs, one total price | `6 x 330 ml for 4.50`, `500 g, 3 for 5.00` |
| Several packs, price of one | `6 x 330 ml, 0.75 each` |
| A number of pieces | `3 for 5.00`, `12 eggs for 3.60`, `200 sheets for 2` |
| A shelf price | `2.49 per kg`, `1.99/lb` |

**Units:** mg, g, kg, oz, lb; ml, cl, dl, L, fl oz, pint, quart, gallon; pieces (pcs, ct), dozen, packs, rolls, sheets, tablets, capsules, pills, eggs, cans, bottles, bags, boxes, bars, pods, washes, loads, diapers, nappies and batteries.

**Currency signs** are optional, before or after the price: `$2.49`, `2,49 €`, `99¢`, `99p`, `2.49 CHF`. All offers must be in one currency.

**Several offers on one line** need a semicolon between them.

## Input that can mean two things

- **oz** is always weight. For a drink, write `fl oz`.
- **fl oz, pint, quart and gallon** are US measures unless you write `UK fl oz` or `UK pint`. If the prices are in £, a pint, quart or gallon needs `US` or `UK`.
- **1,000 g** is read as 1000 g, with a note. `1,500 kg` and `1.500 g` are errors, because the comma or point can be either kind.
- **6 pack** is one pack with 6 pieces. `6 packs` are 6 packs.
- **6 x 330 ml @ 0.75** is an error: it could be the price of one can or of all six. Write `for 4.50` or `0.75 each`.
- **1/2 lb** is an error. Write `0.5 lb`.

## Limits

- 2 to 20 offers, at most 200 characters per offer and 5000 in total. Names have at most 40 characters.
- Prices and amounts are above zero and up to 1000000, with at most 6 decimals. Multipliers go up to 10000. The smallest amount is 0.001 g or 0.001 ml.
- One size per offer: write `20 oz`, not `1 lb 4 oz`, and leave out text in brackets.
- Discounts such as "buy 2 get 1 free" are not worked out. Write what you get and what you pay: `3 x 500 g for 5.00`.
- Quality, deposits, tax and exchange rates are not taken into account.

## FAQ

<details>
<summary>Can I compare a weight with a volume?</summary>

No. 500 g and 500 ml are only the same for water, so the tool never converts one into the other. If you mix them, each kind gets its own ranking. The same goes for counted things: rolls are not compared with sheets.

</details>

<details>
<summary>Is the bigger package always cheaper?</summary>

No. Shops sometimes sell the medium size at a lower unit price, or put only the small size on offer. Enter all the sizes to see it.

</details>

<details>
<summary>How do I compare ounces with grams?</summary>

Just enter them as they are on the package: `12 oz for 3.99` and `500 g for 4.49`. One ounce is exactly 28.349523125 g and one pound is 453.59237 g. Use the field "Weight: price per" to choose the unit of the result.

</details>

<details>
<summary>How exact is the result?</summary>

The ranking uses exact fractions, so two offers are only called a tie if they really cost the same. The unit prices are rounded to 4 decimals, or to more if they are very small or would look the same. Percentages have one decimal, or more if that would show 0 or 100.

</details>

<details>
<summary>Why are US and UK fluid ounces different?</summary>

A US fluid ounce is 29.57 ml and a UK one is 28.41 ml. For pints the difference is larger: 473 ml in the US and 568 ml in the UK.

</details>
