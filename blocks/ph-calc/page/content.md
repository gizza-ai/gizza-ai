## Examples

| You know | Calculate from | Value | Constant | Ions | pH |
|---|---|---|---|---|---|
| The pH | pH | `7.4` | | | 7.400, with [H+] 3.981 × 10⁻⁸ M |
| The hydroxide concentration | [OH-] | `0.05 M` | | | 12.699 |
| 0.01 M HCl | Strong acid | `0.01 M` | | 1 | 2.000 |
| 0.025 M Ba(OH)2 | Strong base | `0.025 M` | | 2 | 12.699 |
| 0.1 M acetic acid | Weak acid | `0.1 M` | `Ka 1.8e-5` | | 2.875 |
| 0.15 M ammonia | Weak base | `0.15 M` | `Kb 1.8e-5` | | 11.213 |

You always get pH, pOH, [H+] and [OH-], and the steps. For weak acids and bases you also get the percentage that is ionized.

## Formulas

- pH = −log10([H+]) and pOH = −log10([OH-]), with concentrations in mol/L (M)
- [H+] = 10^−pH and [OH-] = 10^−pOH
- pH + pOH = 14 and [H+] × [OH-] = 10⁻¹⁴, in water at 25 °C
- **Strong acid or base:** all of it releases its ions, so [H+] or [OH-] is the concentration × the ions per formula unit.
- **Weak acid:** Ka = x² ÷ (C − x), where C is the concentration of the acid and x is [H+]. For a weak base, the same with Kb and [OH-].
- pKa = −log10(Ka), pKb = −log10(Kb), and Ka × Kb = 10⁻¹⁴ for an acid and its conjugate base

**Worked example:** 0.1 M acetic acid with Ka = 1.8 × 10⁻⁵. x = (−Ka + √(Ka² + 4 × Ka × C)) ÷ 2 = 0.001333 M, so pH = −log10(0.001333) = 2.875. Only 1.333% of the acid is ionized. A strong acid of the same concentration has pH 1.

## Constants of common weak acids and bases

At 25 °C. For acids with several steps, this is the first one. Tables differ a little, so use the values from your course if you have them.

| Acid | Ka | pH at 0.1 M |
|---|---|---|
| Hydrofluoric, HF | `6.4e-4` | 2.114 |
| Formic, HCOOH | `1.8e-4` | 2.382 |
| Acetic, CH3COOH | `1.8e-5` | 2.875 |
| Hypochlorous, HClO | `2.9e-8` | 4.269 |
| Hydrocyanic, HCN | `4.9e-10` | 5.155 |

| Base | Kb | pH at 0.1 M |
|---|---|---|
| Methylamine, CH3NH2 | `4.4e-4` | 11.807 |
| Ammonia, NH3 | `1.8e-5` | 11.125 |
| Aniline, C6H5NH2 | `4.3e-10` | 8.817 |

## What you can enter

- **Numbers:** a dot for decimals, also `1.5e-3`, `1.5 x 10^-3` or `1.5 x 10-3`. `1,500` is refused, because it could be 1500 or 1.5. `7,4` is read as 7.4, and a note says so. `10-3` is refused: write `1e-3`. No ranges, fractions, or spaces inside a number.
- **pH and pOH:** from -1.5 to 15.5. Numbers with an exponent or below 0.1 (other than 0) are refused, because they could be a concentration. If you do mean the pH, write `pH 0.05`.
- **Concentrations:** M or mol/L, mM or mmol/L, µM or uM, nM, pM. Without a unit it is M, and a note says so from 1 upward. For [H+] and [OH-], `1` to `14` without a unit is refused, because it could be a pH: write `2 M`.
- **Capital letters matter:** M is molar, m is milli. `5 m` and `5 MM` are refused.
- **Not a concentration in M:** percent, g/L and normality (`0.1 N`) are refused. Leave out names and formulas, so `0.1 M` instead of `0.1 M HCl`.
- **Constant:** only for weak acids and bases. Best with its name: `Ka 1.8e-5`, `pKa 4.76`, `Kb 1.8e-5` or `pKb 4.75`. Without a name, a number below 0.1 is read as Ka (Kb for a base), and for an acid a number from 1 as pKa, both with a note. From 0.1 to below 1 it is refused, because it could be either.
- **pKa for a base:** many tables list the pKa of the conjugate acid, such as 9.25 for ammonia. So a plain `9.25` is refused for a base. Write `pKa 9.25`, and it is converted to pKb.
- **Ions per formula unit:** 1 for HCl or NaOH, 2 for Ca(OH)2, Ba(OH)2 or H2SO4. Only for strong acids and bases.

## Limits

- [H+] and [OH-] from 3.2e-16 to 31 M, acids and bases from 1e-15 to 30 M, Ka and Kb from 1e-20 to 1, at most 100 characters per field.
- pH and pOH have 3 decimals, concentrations 4 significant digits.
- Only for water at 25 °C. At other temperatures pH + pOH is not 14.
- One acid or base alone in water. No buffers, mixtures or titrations, and only the first step of a weak acid with several steps.
- With 2 ions for an acid, both H+ are counted as fully released. Sulfuric acid releases the second one only partly, so its real pH is up to 0.3 higher. A note says so.
- The tool uses concentrations, not activities. From about 1 M, a measured pH can differ clearly.
- It does not check how much of a substance dissolves.

## FAQ

<details>
<summary>How do I find the pH from the concentration?</summary>

For a strong acid such as HCl, take −log10 of the concentration in M: 0.01 M gives pH 2. For a strong base such as NaOH that gives the pOH, and pH = 14 − pOH: 0.01 M gives pH 12. For a weak acid or base you also need Ka or Kb.

</details>

<details>
<summary>What is the difference between [H+] and the concentration of an acid?</summary>

[H+] is what is free in the solution. The concentration of an acid is what you dissolved. They are equal for strong acids, but 0.1 M acetic acid has only 0.001333 M H+. If your number comes from a label or a recipe, choose strong acid or weak acid.

</details>

<details>
<summary>Is my acid strong or weak?</summary>

The common strong acids are HCl, HBr, HI, HNO3, HClO4 and H2SO4 (its first H+). The common strong bases are NaOH, KOH, LiOH, Ca(OH)2 and Ba(OH)2. Nearly everything else, such as acetic acid, HF, phosphoric acid or ammonia, is weak and needs a constant.

</details>

<details>
<summary>Why is the result a little different from my textbook?</summary>

Many books use the shortcut [H+] = √(Ka × C), which is good if less than 5% of the acid is ionized. This tool solves the equation exactly. For 0.01 M HF with Ka 6.8e-4 the shortcut gives 2.584 and the exact pH is 2.640. A note tells you when the shortcut fails.

</details>

<details>
<summary>Can the pH be below 0 or above 14?</summary>

Yes. 2 M HCl has [H+] = 2 M, so its calculated pH is −0.301. Such solutions are concentrated, and the pH you measure will differ from the calculated one.

</details>

<details>
<summary>Why is the pH of 1e-8 M HCl not 8?</summary>

An acid cannot make water basic. Water itself contains about 1e-7 M H+, far more than such a dilute acid adds. With both counted, the pH is 6.978. The tool does this for all acids and bases.

</details>

<details>
<summary>How many decimals of the pH should I report?</summary>

As many as your concentration has significant digits. From 0.010 M, with two digits, report 2.00. The 3 decimals here are for checking and rounding, not a sign of accuracy.

</details>
