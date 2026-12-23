## How to write the equation

| What | Write | Also understood |
|---|---|---|
| Arrow | `->` | `=`, `→`, `<=>`, `⇌` |
| Subscripts and groups | `Ca(OH)2` | `Ca(OH)₂`, `Ca(OH)_2` |
| Charge | `SO4^2-`, `Fe^3+`, `Na^+` | `SO42-`, `SO4 2-`, `SO₄²⁻`, `Fe+3`, `Fe{3+}` |
| Electron | `e^-` | `e-` |
| Hydrate | `CuSO4·5H2O` | `CuSO4.5H2O`, `CuSO4*5H2O` |
| State | `NaCl(aq)`, with (s), (l), (g) or (aq) | |

Capital and small letters matter: `Co` is cobalt and `CO` is carbon monoxide. When there are charges, put spaces around the plus between two substances.

### Examples

- `Fe + O2 -> Fe2O3` gives **4Fe + 3O₂ → 2Fe₂O₃**.
- `MnO4^- + Fe^2+ -> Mn^2+ + Fe^3+` in acidic solution gives **MnO₄⁻ + 5Fe²⁺ + 8H⁺ → Mn²⁺ + 5Fe³⁺ + 4H₂O**.

## How it works

Each element gives one equation: its atoms on the left must equal its atoms on the right. The total charge gives one more. The tool solves these equations together with exact fractions, then scales the solution to the smallest whole numbers. It looks only at atoms and charge. It does not know whether a reaction really happens, and it does not predict products.

## Limits

- One equation at a time, with at most 2,000 characters, 30 substances and 1,000,000 atoms of an element in one formula.
- Abbreviations such as Ph and Et are not supported. Write C6H5 and C2H5.
- Subscripts must be whole numbers. Isotope numbers are not supported, but D and T are.
- In `O2-` or `VO2+` the last digit could be a subscript or a charge. The tool uses the reading that balances and says so. If that does not settle it, it asks you to write `O^2-` or `O2^-`.
- H₂O, H⁺ and OH⁻ are added only if you choose an acidic or basic solution. Electrons are never added. Write `e^-` yourself for a half-reaction.

## FAQ

<details>
<summary>Can I check coefficients I already have?</summary>

Yes. Enter the equation with your coefficients, including fractions such as `1/2 O2`. The result says whether it was already balanced, and gives the smallest whole numbers. A missing coefficient counts as 1.

</details>

<details>
<summary>Why does my equation have no single answer?</summary>

It combines reactions that can happen in any proportion. Carbon can burn to CO and to CO₂, so `C + O2 -> CO + CO2` balances in endless ways. The tool then lists the simplest reactions it is made of.

This also happens with KMnO₄ and H₂O₂ in acid, because H₂O₂ can break down on its own. The atoms alone do not show that all O₂ comes from H₂O₂. Balance the two half-reactions, `MnO4^- + H^+ + e^- -> Mn^2+ + H2O` and `H2O2 -> O2 + H^+ + e^-`, and add them so that the electrons cancel.

</details>

<details>
<summary>Why can my equation not be balanced?</summary>

Usually a substance is missing or a formula has a typing error, such as a zero instead of the letter O. The message names elements that are on one side only. If adding O₂, H₂O, H⁺, OH⁻ or electrons solves it, the message shows the result. This is tried for equations with up to 12 substances.

</details>

<details>
<summary>What about ions that do not change?</summary>

Leave them out. An ion that is the same on both sides, such as Na⁺ in many precipitation reactions, balances in any amount.

</details>
