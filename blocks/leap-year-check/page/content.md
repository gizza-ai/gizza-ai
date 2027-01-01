## Examples

| Input | Result |
|---|---|
| `2024` | Leap year, 366 days: divisible by 4 and not by 100 |
| `2023` | Not a leap year, 365 days: 2023 divided by 4 leaves a remainder of 3 |
| `1900` | Not a leap year: divisible by 100 but not by 400 |
| `2000` | Leap year: divisible by 400 |
| `2000 to 2050` | 13 leap years in 51 years |

## The leap year rule

1. If a year is not divisible by 4, it is not a leap year.
2. If it is divisible by 4 but not by 100, it is a leap year.
3. If it is divisible by 100, it is a leap year only if it is also divisible by 400.

So 1600, 2000 and 2400 are leap years, and 1700, 1800, 1900 and 2100 are not. That makes 97 leap years in every 400 years, and an average year of 365.2425 days, close to the length of the year of seasons.

To count the leap years up to a year, divide it by 4, by 100 and by 400 and drop the remainders. The count is the first number minus the second plus the third. For 2024, that is 506 − 20 + 5 = 491.

## What you can enter

- **One year or a list:** `1900, 2000, 2100`, or one year per line.
- **A range:** `2000 to 2050` or `2000-2050`. The first and the last year both count. If the later year comes first, the range is turned around, with a note.
- **Years BC:** `44 BC`, or `-43` in the numbering of astronomers. That numbering has a year 0, which is 1 BC, so `-4` is 5 BC.
- **A date:** `2024-02-29` or `29/02/2024`. Only its year is used. A range between two dates counts whole years, not the 29ths of February between the dates.

### If something can be read in two ways

- **24** or **'24** is an error, because the century is missing. Write `2024` or `1924`, or `AD 24` for the year 24.
- **2000-24** is an error too. Write both years with four digits.
- **1,900** could be one year or two entries. Write `1900`.
- **300 to 200 BC** needs BC or AD after both years. In a list, BC applies only to the year it is written at, with a note.
- **1900s** could be a decade or a century. Write a range, such as `1900 to 1909`.

## Gregorian and Julian calendar

The Gregorian calendar began in October 1582, and it is the one in general use today. For earlier years, this tool extends its rule back, as ISO 8601 and most software do. This is called the proleptic Gregorian calendar.

People then used the Julian calendar, in which every fourth year is a leap year. The two rules differ only in century years: 1500 was a leap year at the time, but is not one by the Gregorian rule. Britain changed in 1752 and Russia in 1918, so 1700 was still a leap year in Britain, and 1900 in Russia. Choose the Julian calendar for that rule. If the answer depends on it, a note says so.

Before about AD 8, the Romans did not keep leap years regularly. For those years, the answer follows the rule, not what was done at the time.

## Limits

- At most 500 entries and 20,000 characters.
- Years from -99999 to 99999.
- At most 1,000 leap years are listed for all ranges together, but all are counted.
- Hebrew, Islamic, Chinese and other calendars are not supported, and neither are leap seconds.

## FAQ

<details>
<summary>When is the next leap year?</summary>

After 2024, the next leap years are 2028, 2032 and 2036. Enter any year to see the leap year before it and after it.

</details>

<details>
<summary>Why was 1900 not a leap year, but 2000 was?</summary>

Both are divisible by 100, and such years are leap years only if 400 divides them too. 2000 is 5 × 400, but 1900 divided by 400 leaves a remainder.

</details>

<details>
<summary>Why do spreadsheets show 29 February 1900?</summary>

Excel treats 1900 as a leap year, to stay compatible with Lotus 1-2-3, an older program with that mistake. The day never existed in the Gregorian calendar.

</details>

<details>
<summary>Can two leap years be eight years apart?</summary>

Yes, around a century year that is skipped. 1896 and 1904 follow each other, and so do 2096 and 2104.

</details>

<details>
<summary>Was the year 0 a leap year?</summary>

There is no year 0 in the BC and AD count: 1 BC is followed by AD 1. Astronomers and ISO 8601 do have a year 0. It is the same as 1 BC and a leap year by both rules.

</details>
