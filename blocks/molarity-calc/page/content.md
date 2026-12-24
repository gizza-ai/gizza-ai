## Examples

| You want | Molarity | Mass | Volume | Molar mass | Result |
|---|---|---|---|---|---|
| The mass to weigh | `0.5 M` | | `500 mL` | `NaCl` | 14.6099 g |
| The molarity | | `25.2 g` | `0.5 L` | `CH3COOH` | 0.839273 M |
| The volume | `10 mM` | `5 mg` | | `350.4` | 1.42694 mL |
| The molar mass | `0.2 M` | `5.55 g` | `250 mL` | | 111 g/mol |
| The molarity from moles | | `0.133 mol` | `355 mL` | | 0.374648 M |
| The amount in moles | `0.375 M` | | `10 mL` | | 3.75 mmol |

Leave the field you want to calculate empty, or write `solve` in it.

## Formulas

Molarity is the amount of dissolved substance in moles per liter of solution. 1 M is 1 mol/L.

- **Mass** = molarity × volume × molar mass
- **Molarity** = mass ÷ (molar mass × volume)
- **Volume** = mass ÷ (molar mass × molarity)
- **Molar mass** = mass ÷ (molarity × volume)

With the volume in L, the molarity in mol/L and the molar mass in g/mol, the mass is in g.

**Worked example:** 500 mL of 0.5 M sodium chloride. The molar mass of NaCl is 58.44 g/mol, so you need 0.5 mol/L × 0.5 L × 58.44 g/mol = 14.61 g. Dissolve it in less than 500 mL of water, then fill up to 500 mL. Do not add it to 500 mL of water: the volume in the formula is that of the finished solution.

## What you can enter

- **Numbers:** a dot for decimals, also `1.5e-3` or `5 x 10^-3`. `1,500` is refused, because it could be 1500 or 1.5. `12,5` is read as 12.5, and a note says so. No fractions, ranges, or spaces inside a number.
- **Molarity:** M, mM, µM, nM, pM, fM, mol/L, mmol/L, mol/m3 and similar units. You can type u for µ.
- **Mass:** g, mg, µg, ng, pg or kg. Or an amount in mol, mmol, µmol, nmol or pmol; then you need no molar mass.
- **Volume:** L, mL, µL, nL, dL, cL, m3, dm3 or cm3. US and UK units such as gallons have different sizes, so convert them first.
- **Molar mass:** a number in g/mol, a number with kg/mol, Da or kDa, or a formula such as `NaCl`, `Ca(OH)2` or `CuSO4.5H2O`.
- **Numbers without a unit** are read as M, g and L, with a note. A volume from 10 and a molarity from 20 need a unit, because mL or mM is more likely there.
- **Capital letters matter:** M is molar and m is milli, so `5 MM`, `5 Mg` and `5 ML` are refused. `0.5 m` is refused too, because it means molality.

### Formulas of substances

- `Co` is cobalt, `CO` is carbon monoxide. The result lists the atoms that were counted, so you can check this. Formulas in capitals only, such as `CUSO4`, are refused if they are probably meant differently.
- A zero in place of the letter O, as in `H20`, is refused.
- Names and abbreviations such as Tris or EDTA, charges, fractions such as `0.5H2O`, and elements above uranium are not supported. Enter the molar mass as a number.

## Limits

- Values must be above 0, from 1e-30 to 1e15 in M, g, mol, L or g/mol, with at most 100 characters per field.
- Results have 6 significant digits.
- The tool does not know how much of a substance dissolves. It only adds a note above 60 M or 5 g per mL, where almost no solution is possible.
- Purity and density are not considered. For 98% pure powder, divide the calculated mass by 0.98.

## FAQ

<details>
<summary>How do I convert mg/mL to molarity?</summary>

Enter the mass and 1 mL as the volume, with the molar mass. 1 mg/mL of an antibody with 150 kDa is 6.66667 µM. By hand, divide mg/mL by the molar mass in g/mol to get mol/L.

</details>

<details>
<summary>Do I use the molar mass with or without crystal water?</summary>

Use the form in your bottle. Copper sulfate pentahydrate, CuSO4.5H2O, has 249.677 g/mol, and the anhydrous salt 159.602 g/mol. You need over 50% more of the pentahydrate for the same molarity.

</details>

<details>
<summary>What is the difference between molarity and molality?</summary>

Molarity (M) is moles per liter of solution. Molality (m) is moles per kilogram of solvent. In dilute solutions in water they are nearly the same, in concentrated ones they are not. This tool calculates molarity.

</details>

<details>
<summary>Why is the mass slightly different from my textbook?</summary>

Books often use a rounded molar mass, such as 58.44 or 58.5 g/mol for NaCl. The formula gives 58.4398 g/mol here. Enter the number from your book to get its result.

</details>

<details>
<summary>How do I dilute a stock solution?</summary>

That is a different calculation: volume of stock = final molarity × final volume ÷ stock molarity. For 100 mL of 0.1 M from a 5 M stock, take 0.1 × 100 ÷ 5 = 2 mL and fill up to 100 mL.

</details>

<details>
<summary>Can I use this for a liquid such as concentrated acid?</summary>

Yes, for the mass. Divide the calculated mass by the mass fraction, such as 0.37 for 37% hydrochloric acid, and then by the density in g/mL to get the volume to measure.

</details>
