## Examples

| You want | Stock concentration | Stock volume | Final concentration | Final volume | Result |
|---|---|---|---|---|---|
| The volumes to mix | `5 M` | | `0.1 M` | `100 mL` | 2 mL of stock + 98 mL of solvent |
| How far a stock goes | `5 M` | `50 mL` | `1 M` | | 250 mL in total, 200 mL of it solvent |
| The final concentration | `2.04 M` | `25 mL` | | `500 mL` | 0.102 M |
| The stock concentration | | `2 mL` | `48 mM` | `500 mL` | 12 M |
| A 1:10 dilution | | | `1:10` | `500 mL` | 50 mL of stock + 450 mL of solvent |
| Bleach by ppm | `5.25%` | | `1000 ppm` | `1 L` | 19.0476 mL of stock + 980.952 mL of water |
| The dilution factor | `5 M` | | `100 mM` | | 50 |

Leave the field you want to calculate empty, or write `solve` in it.

## Formula

Adding solvent does not change the amount of dissolved substance, so **C1 × V1 = C2 × V2**.

- **Stock volume** V1 = C2 × V2 ÷ C1
- **Final volume** V2 = C1 × V1 ÷ C2
- **Final concentration** C2 = C1 × V1 ÷ V2
- **Stock concentration** C1 = C2 × V2 ÷ V1
- **Solvent to add** = V2 − V1
- **Dilution factor** = C1 ÷ C2 = V2 ÷ V1

**Worked example:** 100 mL of 0.1 M from a 5 M stock. V1 = 0.1 M × 100 mL ÷ 5 M = 2 mL. Take 2 mL of the stock and fill up to 100 mL, which takes about 98 mL of solvent. V2 is the total volume: adding the stock to 100 mL of solvent would give 102 mL.

## What does 1:10 mean?

It is used in two ways, so the result always says how it was read.

| You write | Read as | Dilution factor |
|---|---|---|
| `1:10`, `1/10` or `1 in 10` | 1 part of stock in 10 parts in total | 10 |
| `1+9` | 1 part of stock plus 9 parts of solvent | 10 |
| `1+10` | 1 part of stock plus 10 parts of solvent | 11 |
| `10-fold` | dilution factor 10 | 10 |

Laboratories mostly mean the first. Labels of cleaners and other concentrates often mean 1 part plus 10 parts: write `1+10` for that. `1:1` is refused, because it could mean equal parts or no dilution. For equal parts write `1+1`. `10x` is not a dilution but a concentration: 10 times the working strength.

## What you can enter

- **Numbers:** a dot for decimals, also `1.5e-3` or `5 x 10^-3`. `1,500` is refused, because it could be 1500 or 1.5. `12,5` is read as 12.5, and a note says so. No ranges, or spaces inside a number.
- **No names of substances:** write `5 M`, not `5 M HCl`.
- **Molar concentrations:** M, mM, µM, nM, pM, mol/L, mmol/L. You can type u for µ. Also N (normality).
- **Mass concentrations:** g/L, mg/mL, µg/mL, ng/µL and similar, % (w/v), ppm and ppb.
- **Others:** % (v/v), x as in `10x`, U/mL, cells/mL and CFU/mL.
- **Volumes:** L, mL, µL, nL, dL, cL, m3, dm3 or cm3. Gallons, ounces, cups and spoons have different sizes in different countries, so they are refused. Enter only the number instead: the result is then in the same unit.
- **Different units** are fine if they measure the same, such as mM and M, or %, g/L and ppm. For this, 1% is 10 g/L and 1 ppm is 1 mg/L, and a note says so.
- **Without units:** if both concentrations or both volumes have no unit, they are read as the same unit. If only one of them has a unit, the other is refused.
- **Capital letters matter:** M is molar and m is milli, so `5 MM` and `5 ML` are refused. `5 m` is refused too, because it means molality.

## Limits

- The final concentration cannot be higher than the stock, and the final volume cannot be smaller than the stock volume.
- M cannot be compared with mg/mL or %, because that needs the molar mass: mol/L = g/L ÷ molar mass.
- % by mass (w/w) is refused, because it needs the densities. `ppt` (thousand or trillion?) and IU are refused as well.
- Volumes are assumed to add up. For strong alcohol and acids that is not exact, so always fill up to the final volume.
- Percentages up to 100% (more only for % (w/v)), and ppm up to the whole solution.
- Numbers from 1e-15 to 1e15, at most 100 characters per field. Results have 6 significant digits.
- One dilution, not a series. If less than 1 µL of stock is needed, a note suggests two steps.
- This is for laboratory, school and household solutions. Do not use it for doses of medicines.

## FAQ

<details>
<summary>How much water do I add to dilute a solution?</summary>

The final volume minus the stock volume. To dilute 50 mL of 5 M hydrochloric acid to 1 M, the final volume is 5 × 50 ÷ 1 = 250 mL, so you add about 200 mL of water. With an acid, put most of the water in first and add the acid to it.

</details>

<details>
<summary>Why should I fill up instead of adding the calculated solvent?</summary>

Volumes do not always add up. Alcohol and water, for example, take less space together than apart. If you fill up to the final volume, the concentration is right in any case. For dilute solutions in water the difference is very small.

</details>

<details>
<summary>How do I dilute bleach to a certain ppm?</summary>

Enter the percentage on the bottle as the stock and the ppm as the final concentration. 5.25% is 52,500 ppm, so 1000 ppm is a dilution by 52.5, close to the usual 1:50. Bleach loses strength with age, and percentages differ between products, so follow the label. Always add the bleach to the water, and never mix it with other cleaners.

</details>

<details>
<summary>Can I use this for 37% hydrochloric acid or 96% sulfuric acid?</summary>

Not with the percentage, because that is by mass. Use the molarity on the bottle: 37% hydrochloric acid is about 12 M, 96% sulfuric acid about 18 M. If it is not printed, molarity = % × 10 × density in g/mL ÷ molar mass in g/mol.

</details>

<details>
<summary>How do I make a dilution when the stock volume is too small to measure?</summary>

Dilute in two steps. For a factor of 1,000,000 in 100 mL you would need 0.1 µL. Dilute the stock 1:10 first, then take 1 µL of that and fill up to 100 mL. The factors of the steps are multiplied.

</details>

<details>
<summary>Is the dilution factor the same as the ratio?</summary>

A dilution factor of 10 means that the final volume is 10 times the stock volume. Written as parts of stock and solvent, that is 1+9. Some texts write the second one as 1:9, so check what a protocol means.

</details>
