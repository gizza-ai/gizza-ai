## Examples

| Primer | Primer nM | Na+ mM | Mg2+ mM | dNTPs mM | Nearest neighbor | GC formula | Wallace rule |
|---|---|---|---|---|---|---|---|
| `TTGCTGACAGGATGCAGAAG` | 50 | 50 | 0 | 0 | **52.4 °C** | 46.7 °C | 60 °C |
| the same, more primer | 250 | 50 | 0 | 0 | **54.6 °C** | 46.7 °C | 60 °C |
| the same, more salt | 50 | 100 | 0 | 0 | **55.8 °C** | 51.7 °C | 60 °C |
| the same, PCR buffer | 250 | 50 | 1.5 | 0.8 | **60 °C** | 54.6 °C | 60 °C |
| `GTAAAACGACGGCCAGT` | 50 | 50 | 0 | 0 | **49.2 °C** | 41.9 °C | 52 °C |
| `CGCGAATTCGCG` (self-complementary) | 50 | 50 | 0 | 0 | **43.8 °C** | too short | 40 °C |

The same primer has a different Tm in each buffer. Always write down the method, the salt and the primer concentration with a Tm.

## Which Tm should I use?

- **Nearest neighbor** is the best estimate. It adds up how strongly each pair of neighboring bases holds together, so the order of the bases counts.
- **GC formula** only uses the length, the GC content and the salt. It is a rough value, for primers of about 14 bases or more.
- **Wallace rule** only counts the bases. It is a rough value for short primers, up to about 20 bases, and far too high for longer ones.

## Formulas

- **Nearest neighbor:** Tm = 1000 × ΔH ÷ (ΔS + 0.368 × (N − 1) × ln[Na+] + 1.987 × ln(C ÷ 4)) − 273.15. ΔH and ΔS come from the unified table of SantaLucia (1998), PNAS 95:1460, which has the same values as Allawi and SantaLucia (1997). C is the total concentration of primer strands in mol/L and N the length.
- **Self-complementary primer:** two copies pair with each other, so the formula uses C instead of C ÷ 4, and ΔS is 1.4 lower.
- **GC formula:** Tm = 81.5 + 0.41 × %GC − 675 ÷ N + 16.6 × log10[Na+].
- **Wallace rule:** Tm = 2 × (A + T) + 4 × (G + C).
- **Mg2+** is counted as Na+: [Na+] + 120 × √([Mg2+] − [dNTPs]), all in mM. dNTPs bind Mg2+, so they are subtracted first.

**Worked example:** `TTGCTGACAGGATGCAGAAG` has 10 A or T and 10 G or C. The Wallace rule gives 2 × 10 + 4 × 10 = 60 °C. The GC formula with 50 mM Na+ gives 81.5 + 0.41 × 50 − 675 ÷ 20 + 16.6 × log10(0.05) = 46.7 °C. For the nearest-neighbor method, the table adds up to ΔH = −154.9 kcal/mol and ΔS = −418.7 cal/(mol·K), which gives 52.4 °C with 50 nM primer.

## What you can enter

- **One primer** of 8 to 60 bases, from 5' to 3', in upper or lower case. `5'-ACGT...-3'` works too. A primer marked `3'-...-5'` is turned around, and a note says so.
- **Spaces** are left out, with a note. Two lines, or parts of more than 12 bases, are refused, because they could be two primers.
- **A tail** that does not bind to the template does not belong in the Tm. Enter only the part that binds. Lower case bases are counted too.
- **Degenerate bases** (R, Y, S, W, K, M, B, D, H, V, N) give the lowest and highest value of all variants, up to 4096.
- **Refused:** U (RNA), I (inosine), modifications such as `/5Phos/`, names in front of the sequence, and numbers. A FASTA name on the first line is left out.
- **Primer concentration** from 1 to 100,000 nM. 0.25 µM is 250.
- **Na+** from 1 to 1000 mM. Add K+ and half of the Tris. 0.05 M is 50. Enter 0 only if the buffer has Mg2+ instead.
- **Mg2+** 0, or from 0.01 to 100 mM. **dNTPs** 0, or from 0.01 to 20 mM, all four together: 0.2 mM of each is 0.8.

## Checks

- **Length:** 18 to 30 bases is usual for a PCR primer.
- **GC content:** 40 to 60% is usual.
- **Self-complementary:** a warning if 6 or more bases in a row, or the last 4 or more at the 3' end, can pair with a second copy of the primer. Such primers can form primer dimers.

These are rules of thumb. Many good primers break one of them: the common 17-base primer `GTAAAACGACGGCCAGT` gets a warning for its length.

## Limits

- Real melting temperatures can differ by a few degrees from any formula.
- It is for DNA that matches perfectly: no mismatches, no RNA, no DMSO or formamide.
- The check for self-complementary stretches does not calculate the energy of hairpins or dimers, and it does not compare two different primers.

## FAQ

<details>
<summary>Why does another calculator give a different Tm?</summary>

Most often because of the salt or the primer concentration. Going from 50 to 100 mM Na+ raises the example above by more than 3 °C. Calculators also use other tables or salt corrections: some correct the salt with a formula by Owczarzy, and older ones use the table of Breslauer (1986). With the same SantaLucia table, salt correction and concentrations, this tool gives the same values as Biopython and Primer3.

</details>

<details>
<summary>What does C ÷ 4 mean, and when is it wrong?</summary>

C is the total concentration of the strands, and C ÷ 4 fits two different strands in equal amounts. Primer3 and many other calculators use it for primers too. If there is far more primer than target, as at the start of a PCR, C fits better. The Tm is then about 2 °C higher, and the result shows it on a line of its own.

</details>

<details>
<summary>How do I get the same value as Biopython?</summary>

`Tm_NN` in Biopython has the defaults dnac1 = 25, dnac2 = 25 and Na = 50. That is the same as 50 nM primer and 50 mM Na+ here, because this tool takes both strands together. The GC formula is `Tm_GC` with valueset=3, not its default. For a self-complementary primer, set selfcomp=True and dnac1 to the whole concentration.

</details>

<details>
<summary>Where is the formula 64.9 + 41 × (G + C − 16.4) ÷ N?</summary>

It is nearly the GC formula with 100 mM Na+. Enter 100 for Na+ and 0 for Mg2+, and the GC formula line gives the same value to about 0.2 °C for primers of 14 bases or more.

</details>

<details>
<summary>What annealing temperature should I use?</summary>

A common starting point is 3 to 5 °C below the lower Tm of the two primers. It depends on the polymerase and its buffer, so follow the instructions of the manufacturer and test a gradient if it matters. The Tm of the two primers should be close to each other.

</details>

<details>
<summary>Can I enter a primer pair?</summary>

One at a time. Calculate both with the same concentrations and compare the nearest-neighbor values.

</details>
