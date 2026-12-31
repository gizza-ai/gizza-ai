## About this tool

Use this molecular weight calculator to turn a chemical formula into molar mass,
monoisotopic mass, Hill notation, atom counts, and a per-element composition
table. It is designed for formula checks in the browser: no upload, account, or
network lookup is needed after the page loads.

Worked example: `C8H10N4O2` (caffeine) reports a molar mass of about
`194.194 g/mol`, a monoisotopic mass of about `194.0804 Da`, 24 total atoms, and
composition rows for carbon, hydrogen, nitrogen, and oxygen.

The parser supports normal element symbols and counts (`H2O`, `NaCl`,
`C6H12O6`), nested groups with multipliers (`Ca(OH)2`, `K4[Fe(CN)6]`), and
hydrate dot notation with a leading coefficient (`CuSO4·5H2O`, `CuSO4.5H2O`,
or `Na2CO3*10H2O`). Subscripts pasted from a web page or document (`H₂O`) work
too. Element symbols are case-sensitive, so `Co` means cobalt
while `CO` means carbon plus oxygen.

Limits and edge cases: formulas must use element symbols H through U from the
embedded atomic-mass table. Isotopes (including `D` for deuterium), charges,
structural formulas, fractional counts, and SMILES strings are rejected with an
error. The exact mass is
the sum of each element's most abundant isotope; it is useful for quick checks,
not a substitute for a full isotope-pattern engine.

## FAQ

<details>
<summary>Does this accept SMILES strings?</summary>

No. SMILES parsing needs a chemistry graph engine and is outside this pure
formula parser. Enter the molecular formula instead, such as `C6H6` for benzene
or `C8H10N4O2` for caffeine.

</details>

<details>
<summary>What is the difference between molar mass and monoisotopic mass?</summary>

Molar mass uses standard atomic weights and is reported in `g/mol`. The
monoisotopic mass uses the exact mass of the most abundant isotope for each
element and is reported in daltons (`Da`).

</details>

<details>
<summary>Can I calculate hydrates and grouped formulas?</summary>

Yes. Use parentheses or brackets for groups, such as `Ca(OH)2`, and dot notation
for hydrates, such as `CuSO4·5H2O`. A plain period (`.`) or asterisk (`*`) also
works when the middle dot is inconvenient to type. If a period looks like a
decimal point, as in `C1.5H3`, the calculator asks you to write `·` or `*`. A
period between two possible compounds, as in `Al2O3.2SiO2`, always joins them.

</details>

<details>
<summary>How do I enter a hemihydrate or a fractional formula?</summary>

Counts must be whole numbers, so multiply the formula up and divide the masses.
For `CaSO4·0.5H2O`, enter `2CaSO4·H2O` and halve the result (`145.1415 g/mol`).
For `Fe0.95O`, enter `Fe95O100` and divide by 100. The mass percentages need no
change.

</details>

<details>
<summary>Why does capitalization matter?</summary>

Chemical element symbols are case-sensitive. For example, `Co` is cobalt, but
`CO` is carbon monoxide. The calculator follows that convention: `NACL` or `h2o`
gives an error that points to the capitals.

</details>
