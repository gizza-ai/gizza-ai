## Examples

| Elements | Molar mass | Empirical formula | Molecular formula |
|---|---|---|---|
| `C 40.0%, H 6.71%, O 53.28%` | `180.16` | CH2O | C6H12O6 |
| `Fe 34.97 g, O 15.03 g` | | Fe2O3 | |
| `C 74.02%, H 8.710%, N 17.27%` | `162.3` | C5H7N | C10H14N2 |
| `C 24.3%, H 4.1%, Cl rest` | `99` | CH2Cl | C2H4Cl2 |
| `C 42.1%, H 6.48%, O 51.4%` | | C12H22O11 | |

## How to find an empirical formula

1. Take the mass of each element. With percentages, imagine 100 g: 40.0% is then 40.0 g.
2. Divide each mass by the atomic weight of the element. This gives moles.
3. Divide all moles by the smallest of them.
4. If the ratios are not whole numbers, multiply all of them by the same number until they are.
5. For the molecular formula, divide the molar mass by the mass of the empirical formula. Multiply all atoms by the result.

**Worked example:** 34.97 g of iron and 15.03 g of oxygen. That is 34.97 ÷ 55.845 = 0.6262 mol of Fe and 15.03 ÷ 15.999 = 0.9394 mol of O. The ratio is 1 to 1.5. Rounding would give FeO2, which is wrong. Times 2 it is 2 to 3, so the formula is Fe2O3.

| Ratio ends in | Multiply by |
|---|---|
| .5 | 2 |
| .33 or .67 | 3 |
| .25 or .75 | 4 |
| .2, .4, .6 or .8 | 5 |

## How the tool decides

With large enough numbers, some formula fits any data. So a small deviation alone proves nothing. The tool compares formulas with up to 250 atoms and weighs three things: how simple the formula is, how well the percentages agree, and how well the molar mass agrees. Your numbers may be calculated and exact to the last digit, or measured with an error, so both are considered. Do not round them.

- **Tolerance:** a formula is rejected if one of its percentages differs from yours by more than 0.4 percentage points. Only if your numbers have few digits, rounding may explain up to 1.5. If your percentages do not add up to 100, they are compared as entered and scaled to 100, and the closer one counts. You can set 0.1 to 5.
- **Within the tolerance**, simple formulas are preferred. A larger one still wins if it agrees with clearly more of your digits, or with the molar mass. A larger tolerance prefers simpler formulas.
- **Real molecules:** in a molecule of nonmetals, the atoms that form an odd number of bonds, such as H, N and Cl, are even in number. So C4H9 can only stand for C8H18 or more, and it is not preferred over C9H20 for being simple. Ions and radicals are still possible. If your substance is an ion, enter its molar mass with at least one decimal: with measured percentages and a whole number such as 283, the neutral molecule with one hydrogen atom less or more may be chosen. A hydrocarbon with more hydrogen than CnH2n+2 is impossible, so it only appears if nothing else fits.
- **Not certain:** this note appears if other formulas are about as likely, and names up to five of them. It also appears for percentages without decimals, such as 60%. The molar mass settles most of these cases, and more digits help too.
- **No result:** if nothing fits, or too many formulas do, you get the raw ratios and the closest formulas instead of a guess. An element with less than one atom per 250 of another is reported as a possible impurity.

A result without this note can still be wrong: a measuring error can turn the numbers of one compound into exactly those of another. In tests with more than 350 known compounds and random errors of up to 0.3 points, this happened in about 1 of 150 cases for hydrocarbons and 1 of 650 for other compounds. Hydrocarbons are the hardest: long alkanes differ from each other, and from CH2, by less than such an error. With the exact molar mass it did not happen, so enter it if you know it.

Check the result yourself: the first table shows the ratios before and after multiplying, the second one your percentages next to those of the formula.

## What you can enter

- **Elements:** symbols or English names, before or after the number, such as `C 40.0%` or `40.0% carbon`. One per line or separated by commas.
- **Percent by mass** for all elements, or **masses** for all: g, mg, µg, ng or kg. Use small letters: Mg is magnesium.
- **Sum:** percentages must add up to 100. From 0.5 off there is a note, and more than 1 off is an error, because an element may be missing.
- **The rest:** if you know the last element, write for example `O rest`. Oxygen is never assumed.
- **No unit:** numbers that add up to 100 (within 1) are read as percent, with a note. Others need a unit.
- **Capital letters:** `Co` is cobalt. `CO` is refused, because it could also mean carbon and oxygen.
- **Decimals:** use a dot. `40,0` is read as 40.0, with a note. `1,500` is refused, because it could be 1500 or 1.5.
- **Molar mass:** one number in g/mol, from 1 to 1,000,000. Units such as kDa work too. It is taken as exact to half a unit of its last digit, but never better than 0.2%. Zeros at the end count as digits: 1000000 means 998,000 to 1,002,000, but 1e6 means 500,000 to 1,500,000. If you have a mass and an amount, divide them first: 40.57 g for 0.25 mol is 162.3 g/mol.

Formulas such as CO2 or O2, amounts in mol, atomic percent, ranges, single isotopes and elements above uranium are refused. The limits are 20 elements, 2,000 characters and masses from 1e-12 g to 1e12 g.

The result has the atoms in Hill order: carbon, hydrogen, then alphabetical. Without carbon, all are alphabetical, so sodium chloride is ClNa. If that differs from your order, both are shown.

## FAQ

<details>
<summary>What is the difference between an empirical and a molecular formula?</summary>

The empirical formula is the simplest ratio of the atoms, and the molecular formula their real number in a molecule. Glucose, C6H12O6, and acetic acid, C2H4O2, both have the empirical formula CH2O. Only the molar mass tells them apart.

</details>

<details>
<summary>My percentages do not add up to 100. What now?</summary>

A small difference comes from rounding. If more is missing, an element was not measured. Often it is oxygen, but not always, so the tool does not add it for you. Enter the element with its percentage, or write `O rest` if you are sure.

</details>

<details>
<summary>Why do I get a strange formula such as Mg16O15?</summary>

Measured masses have errors. 2.432 g of magnesium and 1.501 g of oxygen have a ratio of 1.066, which is really 16 to 15 if the numbers are exact. In a school experiment it is MgO with some loss of oxide. The note names MgO, and with a tolerance of 2 it is the result.

</details>

<details>
<summary>How do I use the results of a combustion analysis?</summary>

Calculate the elements first. The mass of carbon is 0.2729 × the mass of CO2, and the mass of hydrogen is 0.1119 × the mass of H2O. If the compound contains only C, H and O, the oxygen is the mass of the sample minus both. Then enter the three masses in g.

For example, 1.000 g of a compound gives 1.466 g of CO2 and 0.600 g of H2O. That is 0.4001 g of C, 0.0671 g of H and 0.5328 g of O, so the empirical formula is CH2O.

</details>

<details>
<summary>Why is there no molecular formula although I entered a molar mass?</summary>

The molar mass must be within 5 % of a whole multiple of the empirical formula mass. For CH2O with 30.026 g/mol, 45 g/mol would be 1.5 units, which is impossible. Then the molar mass or the composition is wrong.

From 1.5 % off, you get the molecular formula but it is marked as not certain. The same happens with large molecules if the molar mass is too rough: 18 kg/mol of H2O units is about 999 of them, but 972 to 1026 are possible.

</details>

<details>
<summary>Can I enter deuterium or another isotope?</summary>

Not directly. The tool counts atoms with standard atomic weights, 1.008 for hydrogen, but a deuterium atom has 2.014. Heavy water is 20.11% deuterium and 79.89% oxygen. Entered as hydrogen, that would give H4O, which is wrong.

Convert the mass first: multiply the mass of deuterium by 1.008 ÷ 2.014 = 0.5005, and write g instead of %. For heavy water, enter `H 10.07 g, O 79.89 g` without a molar mass. The result H2O then stands for D2O. For `D`, `T` or `C-13`, the error message shows the number to multiply by.

</details>

<details>
<summary>Which atomic weights are used?</summary>

The abridged IUPAC standard atomic weights, such as 12.011 for carbon and 1.008 for hydrogen. Many books use 12, 1 and 35.5 instead. That makes a large molecule look one or two hydrogen atoms smaller, so the calculator also checks whether your numbers fit those weights. For technetium, promethium and the elements from polonium to actinium there is no standard value, so the mass number of one isotope is used, with a note.

</details>
