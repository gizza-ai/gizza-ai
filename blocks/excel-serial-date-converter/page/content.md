## Examples

| Enter | Date system | Result |
|---|---|---|
| `45292` | Excel 1900 | 2024-01-01 |
| `45292.5` | Excel 1900 | 2024-01-01 12:00:00 |
| `2024-01-31` | Excel 1900 | 45322 |
| `39267` | Excel 1904 | 2011-07-05 |
| `-1` | Google Sheets | 1899-12-29 |
| `14:24` | any | 0.6 |

## How serial numbers work

A spreadsheet stores a date as a count of days, and the time as a fraction of a day. 0.25 is 06:00, 0.5 is 12:00 and 0.75 is 18:00. The start of the count depends on the program:

| Date | Excel 1900 | Excel 1904 | Google Sheets |
|---|---|---|---|
| 1899-12-30 | none | none | 0 |
| 1900-01-01 | 1 | none | 2 |
| 1900-02-28 | 59 | none | 60 |
| 1900-03-01 | 61 | none | 61 |
| 1904-01-01 | 1462 | 0 | 1462 |
| 2024-01-01 | 45292 | 43830 | 45292 |
| 9999-12-31 | 2958465 | 2957003 | 2958465 |

## What you can enter

- **Serial numbers** use a dot for decimals and no thousands separators or exponents. A plain number is always read as a serial number, so `2024` is a day in 1905 and not a year.
- **Dates** need a day, a month and a year with four digits: `2024-01-31`, `31 Jan 2024`, `January 31, 2024` or `1/31/2024`. Month names must be in English.
- **Times** can follow a date or stand alone: `14:30`, `14:30:15` or `2:30 PM`. Digits after the milliseconds are dropped.
- **Lists** can mix numbers and dates. Put each value on its own line, or separate them with semicolons or tabs. Commas do not separate values. Blank lines are skipped. If one value is wrong, you get an error that names it.

## Limits

- One input can have up to 2,000 values and 100,000 characters.
- Excel dates start on 1900-01-01, or on 1904-01-01 in the 1904 system. Google Sheets dates are converted from 1582-10-15, the start of the Gregorian calendar. All end on 9999-12-31.
- Negative numbers work only for Google Sheets, and only without a time.
- Time zones and UTC offsets are rejected, because serial numbers have none.
- Calculated serial numbers have up to 15 significant digits. Times are rounded to the millisecond.

## FAQ

<details>
<summary>What is the 1900 leap-year bug?</summary>

Excel counts 29 February 1900 as day 60, but 1900 was not a leap year. Lotus 1-2-3 made this mistake first, and Excel copied it to stay compatible. From 1 March 1900 on, the bug has no effect on converted dates. Before that, Excel's numbers are one lower than those in Google Sheets, and Excel shows the wrong weekday. This converter gives the real weekday and explains `60` instead of inventing a date.

</details>

<details>
<summary>Why are my dates four years and one day off?</summary>

The workbook uses the other Excel date system. The same date is 1,462 lower in the 1904 system than in the 1900 system. A number does not show which system it comes from, so choose it above. In Excel for Windows, the setting is under File > Options > Advanced > Use 1904 date system.

</details>

<details>
<summary>How do I show the number as a date in the spreadsheet itself?</summary>

Change the number format of the cell to a date format. If you need text, use `=TEXT(A1,"yyyy-mm-dd")`. To see the number behind a date, change the format of the cell to General or Number.

</details>

<details>
<summary>Why is 03/04/2024 rejected?</summary>

It is March 4 in the United States and 3 April in most other countries. Choose the order above, or write `2024-03-04`. Dates with only one possible reading, such as `31/1/2024`, are accepted.

</details>

<details>
<summary>Why is the time a fraction of a second off?</summary>

The number was probably copied with too few decimals. `45292.52083` is 12:29:59.712, while the full value 45292.5208333333 is 12:30:00. If a result is not a whole second, a note gives the nearest one.

</details>

<details>
<summary>How do I convert a serial number to a Unix timestamp?</summary>

For the 1900 system and dates from 1 March 1900 on, use (serial - 25569) × 86400. This treats the date and time as UTC. 25569 is the serial number of 1970-01-01.

</details>
