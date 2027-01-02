## Examples

| You want | Start amount | Remaining amount | Elapsed time | Half-life | Result |
|---|---|---|---|---|---|
| What is left | `80 mg` | | `24 h` | `8 h` | 10 mg |
| The age of a sample | `13.6 dpm/g` | `10.8 dpm/g` | | `5730 years` | 1905.66 years |
| The age from a percentage | | `25%` | | `5730 years` | 11460 years |
| The half-life | `2.5 kg` | `2.1 kg` | `5 min` | | 19.8777 min |
| The start amount | | `20 mg` | `1 day` | `8 h` | 160 mg |
| Only the percentage | | | `15 years` | `5.27 years` | 13.9052% |
| The number of half-lives | `80 mg` | `10 mg` | | | 3 |
| Decay constant and mean lifetime | | | | `5.27 years` | 0.131527 per year, 7.603 years |

Leave the field you want to calculate empty, or write `solve` in it.

## Formula

After each half-life, half of what was there is left: **N = N0 × (1/2)^(t ÷ T)**, where N0 is the start amount, N the remaining amount, t the elapsed time and T the half-life.

- **Remaining amount** N = N0 × (1/2)^(t ÷ T)
- **Start amount** N0 = N × 2^(t ÷ T)
- **Elapsed time** t = T × log2(N0 ÷ N)
- **Half-life** T = t ÷ log2(N0 ÷ N)
- **Decay constant** λ = ln 2 ÷ T, so that N = N0 × e^(−λt)
- **Mean lifetime** τ = T ÷ ln 2 = 1 ÷ λ, about 1.44 half-lives

**Worked example:** 80 mg with a half-life of 8 hours, after one day. 24 h ÷ 8 h = 3 half-lives, and 80 mg × (1/2)^3 = 80 mg ÷ 8 = 10 mg. So 12.5% is left and 87.5% has decayed.

## How much is left after each half-life?

| Half-lives | Left | Decayed |
|---|---|---|
| 1 | 50% | 50% |
| 2 | 25% | 75% |
| 3 | 12.5% | 87.5% |
| 4 | 6.25% | 93.75% |
| 5 | 3.125% | 96.875% |
| 7 | 0.78125% | 99.21875% |
| 10 | 0.0977% | 99.9023% |

## What you can enter

- **Amounts:** any unit of mass, moles, activity, concentration or number, such as mg, mmol, MBq, mCi, dpm/g, ng/mL or atoms. Common units are converted (mg and g, Bq and Ci). Any other unit must be written the same way in both fields. Leave out names of substances: `80 mg`, not `80 mg caffeine`.
- **Percent left or percent decayed:** `25%` as the remaining amount means that 25% is left. If 25% has decayed, write `25% decayed`. `1/4` also works.
- **Times:** fs, ps, ns, µs, ms, s, min, h, days, weeks, months, years, decades, centuries, thousand years, million years and billion years, also `1 h 30 min` or `3 half-lives`. The elapsed time and the half-life can have different units. A year is counted as 365.25 days and a month as 30.4375 days.
- **`5 m` is refused,** because it could be minutes or months. Dates and `1:30` are refused as well.
- **Instead of the half-life** you can enter a decay constant, such as `0.132 per year`, or a mean lifetime, such as `mean 8267 years`. A loss in percent per year is refused: enter what is left after one year instead.
- **Without units:** if both amounts or both times have no unit, they are read in the same unit. If only one of them has a unit, the other is refused.
- **Numbers:** a dot for decimals, also `1.5e-3` or `5 x 10^-3`. `5,730` is read as 5730 and `2,5` as 2.5, and a note says so. If you mix the two forms, you get an error. No ranges, or spaces inside a number.

## Limits

- The remaining amount cannot be larger than the start amount. This is not a calculator for growth.
- Amounts and the half-life must be above 0. The remaining amount cannot be 0, because a decay never reaches it exactly.
- Results below 1e-300 are shown as "less than 1e-300", not as 0. A start amount above 1e300 is an error.
- Numbers from 1e-30 to 1e30, at most 100 characters per field. Results have 6 significant digits.
- One substance with one constant half-life: no decay chains and no repeated doses.
- There is no table of nuclides or drugs. Look up the half-life and enter it.
- This is not medical advice. Do not use it to decide on a dose.

## FAQ

<details>
<summary>How do I calculate the age of a sample with carbon-14?</summary>

Enter the percentage of carbon-14 that is left and a half-life of 5730 years, and leave the elapsed time empty. With 25% left the sample is 11,460 years old. Laboratories report "radiocarbon years", which are calculated with an older half-life of 5568 years and then corrected with a calibration curve. This tool does not calibrate. After about 50,000 years too little carbon-14 is left to measure.

</details>

<details>
<summary>What is the difference between half-life, mean lifetime and decay constant?</summary>

All three describe the same speed. The half-life is the time until half is left. The mean lifetime is the average time an atom exists before it decays. It is longer, because some atoms last for many half-lives: after one mean lifetime 36.8% is left. The decay constant is 1 divided by the mean lifetime, the share that decays per unit of time at any moment.

</details>

<details>
<summary>How long does it take until a drug has left the body?</summary>

After 5 half-lives about 3% of a single dose is left, which is why 4 to 5 half-lives are often used as a rule of thumb. This holds for drugs that are eliminated in proportion to their concentration. Alcohol, for example, is not. Half-lives differ a lot between people, so ask a doctor or pharmacist about your own case.

</details>

<details>
<summary>Why does my textbook have a slightly different answer?</summary>

Textbooks often round the decay constant first. Cobalt-60 with a half-life of 5.27 years has 13.9% left after 15 years, but with the rounded constant 0.132 per year it is 13.8%. Enter `0.132 per year` as the half-life to calculate with the rounded value.

</details>

<details>
<summary>Does the mass of a radioactive sample halve too?</summary>

The mass of the decaying nuclide does, and so does its activity. The sample as a whole hardly gets lighter, because the atoms turn into other atoms that mostly stay in it.

</details>

<details>
<summary>Can the amount ever reach zero?</summary>

Not in the formula, which halves the amount again and again. A real sample has a whole number of atoms, so at some point the last one decays. A mole of atoms is down to about one after 79 half-lives.

</details>
