## Examples

| Enter | Figures | Result |
|---|---|---|
| `0.0045678` | 3 | 0.00457 |
| `1234.5` | 2 | 1200 |
| `9.996` | 3 | 10.0 |
| `0.04999` | 2 | 0.050 |
| `375.09` | 6 | 375.090 |
| `-87.65` | 1 | -90 |
| `299792458` | 4 | 299800000, or 2.998 × 10^8 |

## Which digits are significant

- Every digit from the first one that is not zero counts. In `0.00457`, the zeros at the start only place the decimal point, so it has three significant figures.
- Zeros between other digits count: `1.05` has three.
- Zeros at the end after a decimal point count: `0.050` has two and `10.0` has three. This tool keeps them.
- Zeros at the end of a whole number are unclear. `1000` could have one, two, three or four significant figures. If the usual reading is wrong for your result, a note gives the clear form, such as 1.0 × 10^3.

## What you can enter

- **Numbers** such as `1234.5`, `-0.00456`, `6.022e23` or `1.2 x 10^-4`. A dot is the decimal mark, so `1.234` is a little over one. Leave out units, currency signs and percent signs.
- **Lists** with one number per line, or separated by tabs or semicolons. Spaces and commas work too if there is only one way to read them, as in `1.5, 2.25`. The result has two columns, the number and its rounded value, which you can paste into a spreadsheet.
- **Commas** in `1,234,567` and `1,234.5` are read as thousands separators, and a note says so. `1,500`, `1,5` and `1,234,56` are rejected until you choose what the comma means. A comma followed by a space or a line end always separates values.
- **Spaces inside a number**, as in `1 500`, are rejected because this could also be two numbers.

## Limits

- 1 to 100 significant figures.
- Up to 2,000 numbers and 100,000 characters at a time. If one value is wrong, you get an error that names it.
- Sizes from 1e-300 up to 9.99e300, positive or negative.
- For a list, the page shows the first 10 notes.
- It does not calculate or apply the significant-figure rules for adding and multiplying. Work out the result first, then round it.

## FAQ

<details>
<summary>How do I round to significant figures by hand?</summary>

Start at the first digit that is not zero and count as many digits as you want to keep. Look at the next digit: if it is 5 or more, add one to the last digit you keep. Replace the dropped digits before the decimal point with zeros, and leave out those after it. For `0.0045678` and three figures, you keep 456, the next digit is 7, and the result is 0.00457.

</details>

<details>
<summary>What is the difference between significant figures and decimal places?</summary>

Decimal places are counted from the decimal point, and significant figures from the first digit that is not zero. `0.012345` is 0.012 to three decimal places and 0.0123 to three significant figures.

</details>

<details>
<summary>Why do I get 5.00 when I enter 5?</summary>

Three significant figures need three digits, so zeros are added. This is right if the 5 is exact, such as a count. If it is a measurement, 5.00 claims more precision than you have, and a note reminds you of that.

</details>

<details>
<summary>Should 2.5 round to 2 or 3?</summary>

Both rules are in use. Schools mostly teach rounding up, which gives 3. NIST and many labs round an exact half to the even digit, which gives 2, so that long lists are not pushed upwards. This only matters if the dropped part is exactly half: 2.51 is 3 with both rules. If your choice changes the result, a note shows the other value.

</details>

<details>
<summary>How many significant figures does zero have?</summary>

None, because it has no digit other than zero. The tool returns `0` or `0.00` as you entered it.

</details>

<details>
<summary>Why does my spreadsheet or program give a different last digit?</summary>

Most programs store numbers in binary, where 1.005 is stored as slightly less than that. Rounded to three figures, they can give 1.00. This tool rounds the digits as you typed them and gives 1.01.

</details>
