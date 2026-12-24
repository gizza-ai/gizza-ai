## Examples

| You enter | Result |
|---|---|
| `2000-01-01 12:00` | JD 2451545, MJD 51544.5 |
| `2026-12-24` | JD 2461398.5, for 00:00 UT |
| `2026-12-24 12:00-05:00` | JD 2461399.20833333, for 17:00 UT |
| `1957 October 4.81` | JD 2436116.31 |
| `2460310.75` | 2024-01-01 06:00:00 UT |
| `MJD 60310` | 2024-01-01 00:00:00 UT |
| `15 March 44 BC` | JD 1705425.5 |

You also get the weekday, the day of the year, and the date in both the Gregorian and the Julian calendar.

## What is a Julian Date?

The Julian Date (JD) counts days, with the time as decimals, from noon UT on 1 January 4713 BC in the Julian calendar. Astronomers use it because the time between two observations is then a simple subtraction.

- **Julian Day Number (JDN):** the whole number of the day that starts at noon. This page shows it for the date, as the JD at noon.
- **Modified Julian Date (MJD):** JD − 2400000.5. It is shorter and starts at midnight. MJD 0 is 1858-11-17 00:00 UT.

A new Julian Day starts at noon, so 00:00 UT always ends in .5. To add a time, divide the hours after noon by 24: 18:00 is 6 hours after noon, or .25.

| Date, 00:00 UT | JD | MJD |
|---|---|---|
| 1970-01-01 | 2440587.5 | 40587 |
| 2000-01-01 | 2451544.5 | 51544 |
| 2024-01-01 | 2460310.5 | 60310 |
| 2025-01-01 | 2460676.5 | 60676 |
| 2026-01-01 | 2461041.5 | 61041 |
| 2027-01-01 | 2461406.5 | 61406 |

## What you can enter

- **Numbers:** `2451545`, `2451545.25`, `JD 0` or `MJD 51544.5`, with a dot for decimals and no exponent.
- **Dates:** `2000-01-31`, `31 Jan 2000`, `January 31, 2000`, `1/31/2000`, or the year and the day of the year, `2000-031`. Month names must be in English. `now` is the current time.
- **Times:** `14:30`, `14:30:15.250` or `2:30 PM`, in UT. For another time zone, add its UTC offset, such as `-05:00`; names such as EST are not accepted. Without a time, 00:00 UT is used. The day can also have decimals, as in `1957 October 4.81`.
- **Years BC:** `44 BC March 15`, or the astronomical year −43 as in `-0043-03-15`.
- **Lists:** one value per line, or separated by semicolons. Dates and numbers can be mixed.

### If something can be read in two ways

- **Small numbers:** `60310` could be a JD or an MJD. The error shows both dates. Write `MJD 60310` or change the setting. From 1000000 on, a number is a JD.
- **Seven digits:** `2024060` is read as a JD, with a note. For day 60 of 2024, write `2024-060`.
- **Day and month:** `03/04/2024` is an error until you choose the order.
- **Early years:** `4 Oct 57` is not accepted. Write `0057`, `57 AD` or `1957`.
- **Commas:** `2,451,545.5` is accepted, with a note. `60,310` could also be 60.31, so it is an error.

## Julian or Gregorian calendar?

The Julian Date has nothing to do with the Julian calendar, apart from its starting point. The calendar matters only for the date that belongs to a JD.

By default, dates up to 4 October 1582 are in the Julian calendar, and the next day is 15 October 1582 in the Gregorian calendar. The ten days between do not exist and give an error. Two settings change this:

- **Gregorian for all dates:** as in ISO 8601 and most software. Before 1582 the result differs from the default, for example by 6 days in 1066.
- **Julian for all dates:** for dates from countries that changed later, such as Britain (1752) or Russia (1918).

## Limits

- Years −9999 to 9999, or JD −1931076.5 to 5373484.5.
- At most 500 values and 50,000 characters at a time. One wrong value stops the list, and the message says which.
- JD and MJD have up to 8 decimals, which is about a millisecond. Digits of a time after the milliseconds are dropped.
- Times are in UT; UTC differs from it by less than a second. Leap seconds, TT, TDB, and heliocentric or barycentric dates (HJD, BJD) are not included.

## FAQ

<details>
<summary>Why does my Julian Date end in .5?</summary>

Because Julian Days start at noon. Midnight is half a day after that, so every date at 00:00 UT ends in .5. If you want the whole number for a date, use the Julian Day Number, which is the JD at noon.

</details>

<details>
<summary>How do I convert an MJD to a JD?</summary>

Add 2400000.5. MJD 60310 is JD 2460310.5. A number such as 60310.5 can also be a reduced JD (RJD), from which only 2400000 was taken off. The two are half a day apart, so check which one your source uses. This page does not read RJD: add 2400000 and enter the JD.

</details>

<details>
<summary>Is this the Julian date on food packaging?</summary>

No. That is usually a year and the day of the year: 24060 or 4060 is day 60 of 2024. Enter `2024-060` to see the date. To go the other way, enter a date and look at the day of the year.

</details>

<details>
<summary>Why is a date before 1582 different in Python or in another converter?</summary>

Python and many programs use the Gregorian calendar for all dates, even before it existed. Choose "Gregorian for all dates" to get the same result.

</details>

<details>
<summary>Why is 44 BC the year −43?</summary>

There was no year 0: 1 BC was followed by AD 1. Astronomers count 1 BC as year 0, so that they can calculate with years, and 44 BC becomes −43.

</details>
