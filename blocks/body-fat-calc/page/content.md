## Examples

| Measurements | Estimate |
|---|---|
| Man, 180 cm, neck 38 cm, waist 90 cm | 19.8% |
| Woman, 165 cm, neck 32 cm, waist 70 cm, hip 95 cm | 24.9% |
| Man, 5 ft 10 in, neck 15 in, waist 34 in | 17.5% |
| Woman, 5 ft 4 in, neck 12 1/2 in, waist 29 in, hip 38 in | 28.6% |

**Worked example:** a man is 180 cm tall, with a neck of 38 cm and a waist of 90 cm. The calculation is 495 ÷ (1.0324 − 0.19077 × log10(90 − 38) + 0.15456 × log10(180)) − 450 = 19.8%. At a weight of 80 kg that is 15.8 kg of fat and 64.2 kg of lean mass.

## How to measure

Use a flexible tape that does not stretch. Keep it level and snug, without pressing into the skin. Measure each place two or three times and use the average.

- **Height:** without shoes.
- **Neck:** just below the larynx (Adam's apple), with relaxed shoulders.
- **Waist, men:** at the navel, after a normal breath out.
- **Waist, women:** at the narrowest point, about halfway between the navel and the breastbone.
- **Hip, women only:** at the widest point of the buttocks.

Small errors matter: with a waist of 91 cm instead of 90 cm, the man in the example gets 20.5% instead of 19.8%.

## What you can enter

- **Units:** write them with the number, such as `180 cm`, `1.80 m`, `15.5 in`, `15 1/2 in` or `5 ft 11 in`. Numbers without a unit are in cm and kg, or in inches and lb if you choose that above.
- **One system for plain numbers:** if one field has a unit of the other system, such as `5 ft 11 in`, write the unit in the neck, waist, hip and weight fields too.
- **Feet with decimals** such as `5.11 ft` are refused, because it could mean 5 ft 11 in or 5 ft 1.3 in.
- **Decimal comma:** `38,5` is read as 38.5, and a note says so.
- **Ranges** such as `38-39` are refused. Enter the average.
- **Weight** is optional and does not change the percentage. Stone is not supported.

| Field | Smallest | Largest |
|---|---|---|
| Height | 120 cm (47.2 in) | 230 cm (90.6 in) |
| Neck | 24 cm (9.4 in) | 70 cm (27.6 in) |
| Waist | 45 cm (17.7 in) | 200 cm (78.7 in) |
| Hip | 60 cm (23.6 in) | 220 cm (86.6 in) |
| Weight | 30 kg (66.1 lb) | 350 kg (771.6 lb) |

The waist and the hip must be larger than the neck. Each field takes at most 100 characters.

## Equations

James Hodgdon and Marcie Beckett of the Naval Health Research Center published the method in 1984, in one report for [men](https://apps.dtic.mil/sti/tr/pdf/ADA143890.pdf) and one for [women](https://apps.dtic.mil/sti/tr/pdf/ADA146456.pdf). It is used in two forms.

For centimeters, by way of body density:

- Men: 495 ÷ (1.0324 − 0.19077 × log10(waist − neck) + 0.15456 × log10(height)) − 450
- Women: 495 ÷ (1.29579 − 0.35004 × log10(waist + hip − neck) + 0.221 × log10(height)) − 450

For inches, straight to percent:

- Men: 86.01 × log10(waist − neck) − 70.041 × log10(height) + 36.76
- Women: 163.205 × log10(waist + hip − neck) − 97.684 × log10(height) − 78.387

If all your lengths are in inches or feet, the result comes from the equation for inches, otherwise from the one for centimeters. The other one is shown below it. The two usually agree within 1 point, and differ more for very low or very high results.

## Body-fat ranges

These are the ranges of the American Council on Exercise (ACE). The tool rounds your percentage to a whole number to find the range.

| Range | Women | Men |
|---|---|---|
| Essential fat | 10 to 13% | 2 to 5% |
| Athletes | 14 to 20% | 6 to 13% |
| Fitness | 21 to 24% | 14 to 17% |
| Average | 25 to 31% | 18 to 24% |
| Obese | 32% and more | 25% and more |

## Limits

- It is an estimate, not a measurement or medical advice. Compared with underwater weighing, the standard error is about 3.5 points for men and 3.7 for women. For about one person in three the estimate is further off than that.
- It is less certain for very lean, very muscular or very heavy people. A note appears when the result is outside the Navy's printed table: 60 to 79.5 in and 9 to 32% for men, 58 to 77.5 in and 21 to 43% for women.
- Results below 2% or above 70% are refused, because the equations do not work there.
- It was made with adults, and it is not valid in pregnancy.
- It is not an official military test. Official tests have their own rounding rules, and the US Army replaced its tape test with the [waist-to-height ratio](https://www.army.mil/article/293753/army_modifies_body_composition_program_adopts_waist_to_height_ratio) in 2026.

## FAQ

<details>
<summary>How accurate is the Navy method?</summary>

About two of three people are within 3.5 to 3.7 points of the value from underwater weighing. That is good for a tape measure, but it cannot tell 18% from 20% with certainty. It is more useful for following a change: measure in the same way, at the same time of day.

</details>

<details>
<summary>Why do women need the hip measurement?</summary>

Women store more fat around the hips, and the equation for women was made with it. The equation for men uses only height, neck and waist, so a hip entered for a man is not used.

</details>

<details>
<summary>Can I use my trouser size as the waist?</summary>

No. Trouser sizes are often smaller than the real waist, and trousers sit lower than the place to measure. Use a tape.

</details>

<details>
<summary>Why does another calculator give a slightly different result?</summary>

It probably uses the other form of the equation. This page shows the result of both. Some calculators also round the measurements first, as the official Navy procedure did: the neck up and the waist down to a half inch.

</details>

<details>
<summary>What is lean mass?</summary>

Everything in your body that is not fat: muscles, bones, organs and water. It is your weight minus the fat mass.

</details>

<details>
<summary>What if the result looks impossible?</summary>

Check the units first, then whether neck and waist are swapped. The line "Read as" shows how your numbers were understood.

</details>
