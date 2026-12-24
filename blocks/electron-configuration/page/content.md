## What you can enter

| What | Write | Also understood |
|---|---|---|
| Atom | `Fe` | `iron`, `26` |
| Positive ion | `Fe^3+` | `Fe3+`, `Fe+3`, `Fe³⁺`, `Fe(III)`, `iron(III)`, `ferric`, `26 3+` |
| Negative ion | `O^2-` | `O2-`, `O-2`, `O²⁻`, `oxide` |
| Isotope | `C` | `C-14`, `14C`, `carbon-14`, `Fe-56 3+` |

You can also put the charge in its own field. A number without a sign is then positive.

### Examples

- `Fe` gives **[Ar] 3d⁶ 4s²**, with 2, 8, 14 and 2 electrons in the shells.
- `Fe^3+` gives **[Ar] 3d⁵**. The two 4s electrons leave first, then one 3d electron.
- `Cr` gives **[Ar] 3d⁵ 4s¹**, not 3d⁴ 4s².

## How it works

Electrons fill the subshells in the Madelung (Aufbau) order: 1s, 2s, 2p, 3s, 3p, 4s, 3d, 4p, 5s and so on. Twenty elements differ from this order, among them Cr, Cu, Pd, La and Lr. They come from a table.

A positive ion loses its outer s and p electrons first, then d, then f. So 4s empties before 3d, and Nd³⁺ is [Xe] 4f³. NIST lists a different ground state for some ions, such as V⁺, Co⁺, Ni⁺ and Y⁺. The tool then shows the NIST value, and a note gives the result of the textbook rule.

The orbital boxes follow Hund's rule: each orbital of a subshell gets one electron before any gets two. The unpaired electrons are counted from the boxes. In a few cases, such as Ce, Sc⁻ and Y⁻, electrons in different subshells have opposite spins. A note then gives the ground term.

**Sources:** atoms and positive ions agree with the [NIST Atomic Spectra Database](https://physics.nist.gov/PhysRefData/ASD/ionEnergy.html). Negative ions with charge 1- agree with the review by Ning and Lu ([J. Phys. Chem. Ref. Data 51, 021502, 2022](https://doi.org/10.1063/5.0080243)), except N⁻, which is not stable.

## Limits

- One atom or ion at a time, with at most 60 characters. Molecules, compounds, lists and excited states are not supported.
- Atoms from element 104 on are calculated or predicted, not measured. For their positive ions, only those that NIST lists are given.
- Negative ions of p-block elements go up to the next noble gas, but not beyond 4-. Hydrogen, alkali, alkaline earth and transition metals can only have 1-.
- Ions with 2- to 4-, such as O²⁻ and N³⁻, follow the filling order. They occur in compounds, not as free ions.
- There are no negative ions for noble gases, Be, Mg, Mn, Zn, Cd and Hg, which bind no extra electron. They are also not given for cerium to lutetium and from francium on. N⁻ is not stable either; the tool shows the filling order with a note.
- `O2-` is read as one oxygen atom with charge 2-, not as O₂⁻. A note says so, also for `Hg22+`. With a space, `Hg2 2+` is rejected as a molecular ion.
- Unclear input is rejected with the fix: `H-1`, `Fe3`, `26+`, `Fe II`, and `CO`, `CN`, `NO`, `NH`, `HF`, `HO`, `HS` and `PO` in capitals. Cobalt is `Co`.

## FAQ

<details>
<summary>Why do some books write 4s² 3d⁶ and others 3d⁶ 4s²?</summary>

Both describe the same atom. The first follows the order of filling, the second sorts by shell. NIST sorts by shell. You can choose the order above.

</details>

<details>
<summary>Why are chromium and copper exceptions?</summary>

The 4s and 3d subshells have almost the same energy. In chromium and copper, moving one electron from 4s to 3d gives a lower total energy. The result is 3d⁵ 4s¹ and 3d¹⁰ 4s¹.

</details>

<details>
<summary>How many valence electrons does the element have?</summary>

For main-group elements, count the electrons in the outermost shell. For transition metals, definitions differ: some count only the s electrons, others add the d electrons. The tool therefore shows the shells and subshells and gives no single number.

</details>

<details>
<summary>What does the shell diagram show?</summary>

It shows how many electrons each shell holds. K, L, M and so on are the shells n = 1, 2, 3 and so on. The drawing is in the style of the Bohr model. Real electrons do not move on circles. The orbital boxes show how the electrons are paired.

</details>

<details>
<summary>What does "Fe II" with a space mean?</summary>

In spectroscopy, Fe I is the neutral atom and Fe II is Fe⁺. In chemistry, iron(II) is Fe²⁺. The tool asks you to write `Fe^+` or `Fe(II)`.

</details>
