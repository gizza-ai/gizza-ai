## How to use it

1. Enter your weight and height with their units.
2. Enter your body-fat percentage. You get your lean mass, your FFMI and the FFMI normalized for height.
3. If you do not know your body fat, leave that field empty. You get three estimates of your lean mass, without an FFMI. Choose a sex, or you get the estimates for both.

**Worked example:** someone weighs 90 kg, is 1.90 m tall and has 12% body fat.

- Lean mass = 90 × (1 − 0.12) = 79.2 kg
- FFMI = 79.2 ÷ 1.90² = 21.94 kg/m²
- Normalized FFMI = 21.94 + 6.3 × (1.8 − 1.90) = 21.31 kg/m²

## What you can enter

| Field | Write it like this | Smallest | Largest |
|---|---|---|---|
| Weight | `80 kg`, `176 lb` | 30 kg (67 lb) | 350 kg (771 lb) |
| Height | `180 cm`, `1.80 m`, `71 in`, `5 ft 11 in`, `5'11"` | 120 cm (4 ft 0 in) | 230 cm (7 ft 6 in) |
| Body fat | `15` or `15%` | 2% | 70% |

- **Units are required** for weight and height, because 80 could be kg or lb.
- **Feet with decimals** such as `5.11 ft` are refused. It could mean 5 ft 11 in or 5 ft 1.32 in.
- **Body fat is a percentage**, so write `15`, not `0.15`.
- **Decimal comma:** `80,5 kg` is read as 80.5 kg, and a note says so.
- **Not accepted:** stone (1 stone is 14 lb), fractions such as `10 1/2 in`, and ranges such as `12-18%`.

Each field takes at most 100 characters. A weight and height that give a BMI under 10 or over 100 are refused, because then a number or a unit is probably wrong.

## Formulas

**With body fat**

- Lean mass = weight × (1 − body fat ÷ 100)
- FFMI = lean mass in kg ÷ (height in m)²
- Normalized FFMI = FFMI + 6.3 × (1.8 − height in m)

The normalized value is meant for comparing people of different heights. The factor 6.3 is the one in the [summary of the 1995 study by Kouri and others](https://pubmed.ncbi.nlm.nih.gov/7496846/). Many websites use 6.1 instead. At 1.90 m that makes the result 0.02 higher.

**Without body fat**, with W for the weight in kg and H for the height in cm:

| Formula | Men | Women |
|---|---|---|
| Boer (1984) | 0.407 W + 0.267 H − 19.2 | 0.252 W + 0.473 H − 48.3 |
| James (1976) | 1.1 W − 128 (W ÷ H)² | 1.07 W − 148 (W ÷ H)² |
| Hume (1966) | 0.32810 W + 0.33929 H − 29.5336 | 0.29569 W + 0.41813 H − 43.2933 |

A man of 80 kg and 180 cm gets 61.42 kg (Boer), 62.72 kg (James) and 57.79 kg (Hume).

## Limits

- **The result is as good as the body-fat figure.** For someone of 80 kg and 180 cm, 3 points of body fat change the FFMI by 0.74. That is why the result also shows the FFMI for 3 points less and 3 points more.
- **The estimates do not see muscle.** Two people with the same sex, weight and height get the same lean mass, also if one of them trains and the other does not.
- **James stops at a high BMI.** Above a BMI of 42.97 for men and 36.15 for women, the formula gives less lean mass for more weight. The tool shows no James value there.
- **Very low weight:** a formula that would leave less than 2% body fat gets no value.
- **Adults only.** It is not for children, for a diagnosis or for drug doses.

## FAQ

<details>
<summary>Is an FFMI of 25 the natural limit?</summary>

That number comes from one study. Kouri and others looked at 157 male athletes in 1995, 74 of whom had not used steroids. The normalized FFMI of those 74 went up to 25.0. It is the highest value in one sample, not a proven limit. An FFMI above 25 does not show that someone used steroids, and one below 25 does not show that someone did not.

</details>

<details>
<summary>What is a good FFMI for women?</summary>

This tool gives no limit or rating for women. The study behind the number 25 had only male athletes, and its height correction was made for a man of 1.80 m. For women the FFMI is most useful for following your own change over time.

</details>

<details>
<summary>What is the difference between FFMI and BMI?</summary>

BMI divides the whole weight by the height squared. FFMI uses only the lean mass, so body fat does not raise it. Two people with the same BMI can have a very different FFMI.

</details>

<details>
<summary>How do I find my body-fat percentage?</summary>

A DXA scan, skinfold calipers, a body-composition scale or a tape measure can give one. The [body fat calculator](/tools/body-fat-calc/) estimates it from a few circumferences. All of them have an error of some points, so use the same method each time.

</details>

<details>
<summary>Why do the three lean-mass formulas differ?</summary>

Each was made with a different group of people. None is right for everybody, so the tool shows all three and no average.

</details>

<details>
<summary>Why does another FFMI calculator give a slightly different number?</summary>

It probably uses the factor 6.1 for the normalized value. The difference is zero at 1.80 m and 0.04 at 1.60 m. The FFMI without normalization should be the same.

</details>
