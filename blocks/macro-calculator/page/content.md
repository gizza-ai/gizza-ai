## How to use the macro calculator

1. Choose what you want to calculate.
2. Fill in the fields that appear, each with one value.
3. Read the grams per day, the grams per meal and the notes.

| Calculation | You enter | You get |
| --- | --- | --- |
| Grams from calories and percentages | Calories, and a percentage for carbohydrate, protein and fat | Grams of each |
| Grams from calories and body weight | Calories, body weight, protein per kg or lb, fat as a percentage | Grams of each; carbohydrate gets the calories that are left |
| Calories from grams | Grams of each, and alcohol if you like | Calories and percentages |

## The calculation

Each gram gives a fixed amount of energy. These are the general Atwater factors, as listed in FAO Food and Nutrition Paper 77.

| | Energy per gram | Range for adults, % of calories |
| --- | --- | --- |
| Carbohydrate | 4 kcal | 45 to 65% |
| Protein | 4 kcal | 10 to 35% |
| Fat | 9 kcal | 20 to 35% |
| Alcohol | 7 kcal | none |

**Grams = calories × percentage ÷ energy per gram**

### Example with percentages

2,000 kcal with 40% carbohydrate, 30% protein and 30% fat:

- Carbohydrate: 2,000 × 40% ÷ 4 = 200 g
- Protein: 2,000 × 30% ÷ 4 = 150 g
- Fat: 2,000 × 30% ÷ 9 = 66.67 g

### Example with body weight

2,500 kcal, 80 kg, 2 g of protein per kg and 25% fat:

- Protein: 80 × 2 = 160 g, which is 640 kcal
- Fat: 2,500 × 25% ÷ 9 = 69.44 g, which is 625 kcal
- Carbohydrate: (2,500 − 640 − 625) ÷ 4 = 308.75 g

## What you can enter

- **Calories:** `2000`, `2,000 kcal` or `8400 kJ`, from 100 to 20,000 kcal. A number without a unit is kcal, and `cal` is read as kcal. 1 kcal is 4.184 kJ.
- **Percentages:** `40` or `40%`. A number of 1 or less needs the percent sign, because `0.4` could mean 40%.
- **Body weight:** `80 kg` or `176 lb`, from 25 to 400 kg. The unit is required.
- **Protein per body weight:** `2 g/kg` or `0.9 g/lb`, from 0.1 to 10 g/kg. The unit is required.
- **Grams:** `150` or `150 g`, up to 3,000 g. Alcohol is in grams of pure alcohol, not in drinks.
- **Meals:** a whole number from 1 to 12. All meals are equal.

Each value can have up to 4 decimals. Results are rounded to 2 decimals.

## Limits

- This tool does not choose your calorie target. The [TDEE calculator](/tools/tdee-calculator/) estimates one.
- It has no diet presets, and it is not meant for children, pregnancy or illness. Ask a doctor or dietitian in those cases.
- The ranges for adults are the Acceptable Macronutrient Distribution Ranges of the Institute of Medicine (2005). They describe healthy adults in general and are not personal advice.

## Questions

<details>
<summary>In which order do I read a ratio such as 40/30/30?</summary>

There is no fixed order. Many sources write carbohydrate, protein, fat, and others start with protein. That is why each share has its own field here, and a ratio in one field is an error.

</details>

<details>
<summary>What if my percentages do not add up to 100?</summary>

A sum from 99 to 101 is accepted, for example 33 + 33 + 33. The percentages are used as written and a note shows how many calories the grams give. With any other sum you get an error that shows the sum.

</details>

<details>
<summary>Why do I get an error that nothing is left for carbohydrate?</summary>

Protein and fat together then need more calories than your target. The message says how far to raise the calories, or how far to lower protein or fat.

</details>

<details>
<summary>Why does a food label show other calories?</summary>

Labels round their values. Some also count fibre and sugar alcohols with less energy than 4 kcal per gram, and kilojoules on labels often come from rounded factors: 17 kJ for protein and carbohydrate, 37 kJ for fat and 29 kJ for alcohol.

</details>

<details>
<summary>How do I plan for alcohol?</summary>

Subtract 7 kcal for each gram of pure alcohol from your calories, and split the rest. To see the share of alcohol in a day, choose "Calories from grams" and fill in the alcohol field.

</details>
