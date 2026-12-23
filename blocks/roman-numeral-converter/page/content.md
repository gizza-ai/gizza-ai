## Examples

- `2026` is **MMXXVI**: MM (2000) + XX (20) + VI (6).
- `MCMXCIV` is **1994**: M (1000) + CM (900) + XC (90) + IV (4).
- `22, 12, 2026` gives **XXII**, **XII** and **MMXXVI**, the parts of a date.
- `25000` is **X̅X̅V̅**. A line above a letter makes it worth 1000 times as much.

## Letters and pairs

| Letter | Value | | Pair | Value |
|---|---|---|---|---|
| I | 1 | | IV | 4 |
| V | 5 | | IX | 9 |
| X | 10 | | XL | 40 |
| L | 50 | | XC | 90 |
| C | 100 | | CD | 400 |
| D | 500 | | CM | 900 |
| M | 1000 | | | |

Write the thousands first, then the hundreds, tens and ones. The six pairs are the only ones where a smaller letter comes first and is subtracted. In standard form I, X, C and M occur at most three times in a row, and V, L and D are never repeated.

## What you can enter

- **Numbers** are whole numbers from 1 to 3,999,999, written with digits only. Signs, decimals and thousands separators are rejected.
- **Numerals** can have capital or small letters. Unicode numerals such as `Ⅻ` work too.
- **Lists** can mix both. Separate the values with commas, semicolons or new lines, and leave no spaces inside a value. If one value is wrong, you get an error that names it.
- **Overlined letters** are typed with an underscore before each letter: `_X_X_V` is 25,000. Pasted overlines work too. Brackets such as `(IV)` are rejected, because they mean 4000 for some people and 4 for others.

## Limits

- The input can have up to 10,000 characters.
- Enter only the values. Numerals inside a sentence are not found.
- Fractions and the old forms with a reversed C are not supported.

## FAQ

<details>
<summary>How do I write a date in Roman numerals?</summary>

Enter the day, month and year as a list, in the order you want: `22, 12, 2026` gives XXII, XII and MMXXVI. Then join them with dots or dashes, for example XXII.XII.MMXXVI.

</details>

<details>
<summary>Is 4 written IV or IIII?</summary>

IV is the standard form. IIII is common on clock faces and in old inscriptions. The converter reads such forms, with up to four equal letters, and shows the standard one. `MDCCCCX` on Admiralty Arch in London is 1910, which is MCMX in standard form.

</details>

<details>
<summary>Why is IC not 99?</summary>

I is only subtracted from V and X. 99 is 90 + 9, so it is written XCIX. The converter rejects numerals such as IC, IIX or VV and says what is wrong, because there is no agreed way to read them.

</details>

<details>
<summary>What is the largest Roman numeral?</summary>

Without lines above the letters it is 3999, MMMCMXCIX. With lines this converter goes up to 3,999,999. If the lines are lost when you paste the result somewhere, choose the underscore form.

</details>

<details>
<summary>Is there a Roman numeral for zero?</summary>

No. Medieval scholars sometimes wrote N, for the Latin word nulla, but it is not part of the system. Negative numbers have no numeral either.

</details>

<details>
<summary>Why is 1,994 rejected?</summary>

It could be the number 1994 or a list of 1 and 994. Write `1994` for one number, or `1, 994` with a space after the comma for two.

</details>
