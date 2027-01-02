## Examples

- `7%` is 53 mmol/mol and means an estimated average glucose of 154 mg/dL (8.6 mmol/L).
- `48 mmol/mol` is 6.5% and means about 141 mg/dL (7.8 mmol/L).
- `154 mg/dL` as an average is 8.55 mmol/L and means an estimated A1C of 7.0%.

## Conversion table

| A1C (%) | A1C (mmol/mol) | Average glucose (mg/dL) | Average glucose (mmol/L) | 95% of people (mg/dL) |
|---|---|---|---|---|
| 5 | 31 | 97 | 5.4 | 76 to 120 |
| 6 | 42 | 126 | 7.0 | 100 to 152 |
| 7 | 53 | 154 | 8.6 | 123 to 185 |
| 8 | 64 | 183 | 10.2 | 147 to 217 |
| 9 | 75 | 212 | 11.8 | 170 to 249 |
| 10 | 86 | 240 | 13.4 | 193 to 282 |
| 11 | 97 | 269 | 14.9 | 217 to 314 |
| 12 | 108 | 298 | 16.5 | 240 to 347 |

Glucose values: table 2 of the [ADAG study](https://pmc.ncbi.nlm.nih.gov/articles/PMC2742903/). The last column is wide: two people with the same A1C can have quite different averages.

## What you can enter

| Quantity | Unit | Limits |
|---|---|---|
| A1C (NGSP, also called DCCT) | `%` | 3 to 20 |
| A1C (IFCC) | `mmol/mol` | 10 to 195 |
| Average glucose | `mg/dL` | 40 to 525 |
| Average glucose | `mmol/L` | 2.2 to 29 |
| Average glucose | `g/L` | 0.4 to 5.25 |

**The unit is required.** 7 can be an A1C of 7% or an average of 7 mmol/L. 48 can be 48 mmol/mol or 48 mg/dL.

**mmol/mol and mmol/L are different things.** An A1C of 48 mmol/mol is 6.5%, not 48%. An average glucose of 48 mmol/L is not possible in daily life.

**One exact value.** Ranges, `<` and `>`, and two values such as `7% (53 mmol/mol)` are refused. `7,5%` is read as 7.5, and a note says so. A comma before exactly three digits, as in `1,540`, is refused. The field takes at most 100 characters.

## Formulas

- **Average glucose in mg/dL** = 28.7 × A1C − 46.7, with A1C in %
- **Average glucose in mmol/L** = 1.5944 × A1C − 2.594
- **A1C from an average:** the same equations, solved for A1C
- **A1C in %** = 0.09148 × (mmol/mol) + 2.152
- **A1C in mmol/mol** = 10.93 × (%) − 23.50
- **Glucose:** 1 mmol/L = 18.016 mg/dL, from the molar mass of 180.16 g/mol

The first three come from the ADAG study (Nathan et al., Diabetes Care 2008). The A1C units use the [NGSP master equation](https://ngsp.org/ifccngsp.asp).

The study rounded the factor to 18 for its mmol/L equation. So 7% gives 8.57 mmol/L, while 154.2 mg/dL is 8.56 mmol/L. Published tables also differ by 0.1 mmol/L in places. For 8% you can find 10.1 or 10.2.

Only the result is rounded. 42 mmol/mol is 5.994%, shown as 6.0%, so it gives 125 mg/dL and not the 126 mg/dL of exactly 6%.

## How reliable is it?

- **An average is not a single reading.** Only enter glucose that is an average over about 3 months. A fasting value or one fingerstick cannot be converted.
- **It is an estimate.** In the study, 9 of 10 people had an average within 15% of the calculated one.
- **The study covers a limited range.** Its table goes from 5 to 12% A1C, and 98.5% of its samples were from 4 to 10%. Outside these ranges a note says that the result is less reliable.
- **95% range:** it is shown for an A1C of 5 to 12%. Between whole percentages it is read off the study's table with a straight line.
- **Who was studied:** 507 adults from 18 to 70 with stable type 1, type 2 or no diabetes. Children were excluded, and people of Asian and African descent were underrepresented.
- **When the A1C itself can mislead:** anemia, blood loss or transfusion, hemoglobin variants, kidney or liver disease, and pregnancy. The study excluded these people.

## A1C ranges used in diagnosis

This converter does not judge your value. For reference, these are the cut-offs of the American Diabetes Association, as listed by the [NIDDK](https://www.niddk.nih.gov/health-information/diagnostic-tests/a1c-test):

| Range | A1C |
|---|---|
| Normal | below 5.7% |
| Prediabetes | 5.7 to 6.4% |
| Diabetes | 6.5% or above |

They are diagnostic cut-offs for a lab test of blood from a vein, and **a doctor has to confirm them**, usually with a second test. An A1C estimated from glucose readings cannot be used for this. Treatment goals are different numbers and are personal.

## FAQ

<details>
<summary>What average glucose is an A1C of 7%?</summary>

About 154 mg/dL or 8.6 mmol/L: 28.7 × 7 − 46.7 = 154.2. For 95% of people with that A1C the average is between 123 and 185 mg/dL.

</details>

<details>
<summary>How do I convert mmol/mol to %?</summary>

Multiply by 0.09148 and add 2.152. 53 mmol/mol is 0.09148 × 53 + 2.152 = 7.0%.

</details>

<details>
<summary>Can I convert my fasting glucose to A1C?</summary>

No. A1C follows the average of the whole day over about 3 months, including after meals. One fasting value says little about that average.

</details>

<details>
<summary>Why does my sensor app show another A1C?</summary>

Sensors (CGM) show the glucose management indicator, GMI. It uses a newer equation: GMI = 3.31 + 0.02392 × average in mg/dL. At 154 mg/dL both give 7.0%. At 220 mg/dL GMI is 8.6%, while this converter gives 9.3%.

</details>

<details>
<summary>Why does my meter show a different average?</summary>

A meter only averages the moments when you measured, often before meals. The A1C reflects all hours of the day, and the last month counts more than the months before.

</details>

<details>
<summary>My old lab report has a lower percentage. Which scale is it?</summary>

Japan (JDS), Sweden (Mono-S) and the first IFCC reports used percentages that are lower for the same blood. This converter only takes NGSP percentages, which are the usual ones today.

</details>
