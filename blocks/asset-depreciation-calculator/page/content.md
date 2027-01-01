## Examples

**Straight line.** A machine costs 30,000, is worth 7,500 after 10 years, and loses the same amount every year: (30,000 - 7,500) / 10 = **2,250**.

**Double-declining balance.** Cost 2,400, salvage value 300, life 10 years, factor 2. The rate is 2 / 10 = 20% of the book value: **480** in year 1, 384 in year 2, and so on. In year 10 the formula gives 64.42, but only **22.12** is left above the salvage value, so that year is cut.

**MACRS.** Office furniture for 10,000 is 7-year property. The deductions are **1,429**, 2,449, 1,749, 1,249, 893, 892, 893 and 446. That is 8 years, because the first and the last year count as half years.

## The methods

| Method | Depreciation per year | Spreadsheet function |
|---|---|---|
| Straight line | (cost - salvage value) / life | SLN |
| Declining balance | book value × factor / life | DDB, or VDB with the switch |
| Sum of the years' digits | (cost - salvage value) × years left / (1 + 2 + … + life) | SYD |
| Units of production | (cost - salvage value) × units in the year / total units | none |
| MACRS | cost × the percentage in IRS Publication 946, Table A-1 | none |
| Excel's DB function | book value × a rate rounded to 3 decimals | DB |

For double-declining balance use the factor 2, and for 150% declining balance 1.5. If you know the yearly rate instead, multiply it by the life: 20% a year over 10 years is the factor 2.

## What to enter

- **Cost and salvage value:** an amount, with or without a currency sign. The salvage value can also be a percentage of the cost, such as `10%`.
- **Useful life:** years, such as `10` or `7.5`, or months with the word: `60 months`. If it is empty, 10 years are used and a note says so. The sum of the years' digits and Excel's DB need whole years.
- **Months in use in the first year:** 6 if you use the asset from 1 July and your year is the calendar year. The rest moves to an extra year at the end.
- **Units per year:** one line per year. A single number counts for every year until the total is reached.

### Input that can be read in two ways

- **`1,500`** is read as 1500, with a note. **`1.500`** is an error, because it could be 1500 or 1.5.
- **Salvage value `0.1`** is ten cents. Write `10%` for a tenth of the cost.
- **Useful life `60`** is 60 years, with a note. Write `60 months` for 5 years.
- **Factor `20%`** is an error, because it looks like a yearly rate. `200%` and `150%` are fine.
- **Months `7`** means 7 months in use, not July.
- **Units `100,200`** is an error, because it could be one number or two years. Put each year on its own line.

## How the schedule ends

- **The book value never falls below the salvage value.** A declining balance is cut in the year in which it would.
- **A declining balance can also end above the salvage value.** The result then shows how much is left. Tick "Switch to straight line" to depreciate all of it.
- **Rounding:** every year is rounded to cents. The last depreciation takes the difference, so that the total is exactly the cost minus the salvage value. A note says so if this changes the last amount.
- **A part of a year at the start:** depreciation is calculated per year of use and then divided over your book years, as the VDB function does with parts of years. Excel's DB has its own rule for the last part, and this calculator follows it for that method.

## Limits

- One asset. Cost below 10^12, useful life up to 100 years, factor up to 10.
- At most 100 years of units and 5,000 characters in that field, and 100 characters in every other field.
- MACRS: 3-, 5-, 7-, 10-, 15- and 20-year property with the half-year convention. Not included: the mid-quarter convention, the mid-month convention for buildings, Section 179 and bonus depreciation.
- No tax tables of other countries. This is not tax advice.

## FAQ

<details>
<summary>Which depreciation method should I use?</summary>

For your own books, straight line is the usual choice if the asset loses value evenly. A declining balance or the sum of the years' digits fits assets that lose most of their value early, and units of production fits machines and vehicles that wear out by use. For tax, the law of your country decides.

</details>

<details>
<summary>Why does double-declining balance not reach the salvage value?</summary>

Every year takes a percentage of what is left, so something always remains. With a low salvage value the schedule ends above it. Switching to straight line in the later years solves this, and it is what the VDB function does. With a high salvage value the opposite happens: the last years are cut.

</details>

<details>
<summary>Why does MACRS ignore the salvage value?</summary>

Under the US tax rules the whole cost is depreciated, down to 0. If you enter a salvage value, a note says that it is not used.

</details>

<details>
<summary>Why does 5-year property have 6 years of depreciation?</summary>

The half-year convention treats every asset as if it was placed in service in the middle of the year. The first year therefore counts half a year, and the other half follows in year 6.

</details>

<details>
<summary>Why does my own MACRS calculation differ by a few cents?</summary>

The percentages in Publication 946 are rounded, and chosen so that each column adds up to 100%. In the 7-year column, years 5, 6 and 7 are 8.93%, 8.92% and 8.93%. An unrounded formula gives about 8.925% in all three. This calculator uses the printed table. On a US tax return amounts are often rounded to whole dollars as well.

</details>

<details>
<summary>What is the difference between DB and DDB in Excel?</summary>

DDB takes a factor and divides it by the life. DB calculates the rate from the cost and the salvage value, so that the book value ends close to the salvage value, and rounds that rate to 3 decimals. For that reason it usually misses the salvage value by a small amount.

</details>
