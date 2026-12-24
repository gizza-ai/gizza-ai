# Unix Timestamp Converter

Convert Unix epoch timestamps into readable UTC dates, or parse common date strings back into epoch values. The tool auto-detects the direction by default: a numeric input becomes a date, while a date/time string becomes timestamp values.

## What it supports

- Unix timestamps in **seconds**, **milliseconds**, **microseconds** or **nanoseconds**.
- Automatic unit detection by timestamp magnitude, with a manual unit override when you need it.
- ISO 8601 / RFC 3339 dates such as `2023-11-14T22:13:20Z` or `2023-11-15T00:13:20+02:00`.
- Fractions of a second, as in `2023-11-14T22:13:20.123Z`, kept to the nanosecond in both directions.
- The ISO 8601 basic format, such as `20231114T221320Z`.
- RFC 2822 email dates, Unix `date` output, slash dates, dotted dates and month-name dates.
- A timezone written as an offset (`+02:00`, `+0200`), `Z`, `UTC`, `GMT` or a US name (`EST`, `EDT`, `CST`, `CDT`, `MST`, `MDT`, `PST`, `PDT`).
- UTC output including ISO 8601, RFC 2822, calendar components, day-of-year and ISO week.
- Date-to-timestamp output in all four units at once: seconds, milliseconds, microseconds and nanoseconds.

## Modes

- **auto** — default. Numeric input is treated as a timestamp; non-numeric input is parsed as a date.
- **to-date** — force timestamp-to-date conversion.
- **to-timestamp** — force date-to-timestamp conversion.

When parsing a wall-clock date with no explicit timezone, the tool assumes UTC and sets `assumed_utc: true` in the output. If the input carries an offset, the instant is shifted to UTC before timestamps are returned.

## How ambiguous dates are read

- **Slashes and dashes** are read month first: `03/04/2023` is March 4. If the first number is above 12 it must be the day, so `14/11/2023` is November 14.
- **Dots** are read day first: `03.04.2023` is April 3.
- **Two-digit years** 00–69 mean 2000–2069 and 70–99 mean 1970–1999. RFC 2822 email dates follow that standard instead and switch at 50. Dashed dates such as `03-04-23`, where the year could come first or last, are refused.
- **A month and year alone**, such as `November 2023`, mean the first of the month.
- **A date without a time** means midnight.
- `24:00:00` is midnight at the end of the day. A leap second, `23:59:60`, counts as the following second, as in Unix time.

To avoid any doubt, write the year first: `2023-04-03`.

## Examples

- `1700000000` → `2023-11-14 22:13:20 UTC`
- `1700000000000` → auto-detected as milliseconds and converted to the same instant.
- `2023-11-15T00:13:20+02:00` → `1700000000` seconds.
- `2023-11-14T22:13:20.123Z` → `1700000000123` milliseconds.
- `January 1, 1970` → `0` seconds (assumed UTC midnight).

Everything runs locally in your browser or the gizza CLI; your dates never leave your device.

## FAQ

<details>
<summary>How does it know whether my number is seconds or milliseconds?</summary>

By magnitude: a 10-digit value like `1700000000` reads as seconds, 13 digits as
milliseconds, 16 as microseconds, 19 as nanoseconds. `detected_unit` in the
result shows which one was used.

That breaks for unusual instants, so set the **unit** yourself for these:

- Millisecond timestamps from 1970 to early 1973 have few digits and read as seconds.
- Seconds from `100000000000` (the year 5138) up read as milliseconds.

</details>

<details>
<summary>Why does 20231114 or 2023 give a date in 1970?</summary>

A value made only of digits is read as a timestamp, so `20231114` is about 20
million seconds after 1970. For the date, write `2023-11-14` or set **mode** to
**to-timestamp**. A year alone is not a date; write `2023-01-01`.

</details>

<details>
<summary>What timezone are converted dates shown in?</summary>

Output is always **UTC** — ISO 8601, RFC 2822, and the calendar breakdown all
describe the UTC instant. Going the other way, a date string with an offset like
`+02:00` is shifted to UTC first; a wall-clock date with *no* timezone is assumed
to be UTC and the result is flagged with `assumed_utc: true` so you can tell.

</details>

<details>
<summary>Which date-string formats can it parse?</summary>

ISO 8601 / RFC 3339 (`2023-11-14T22:13:20Z`, `20231114T221320Z`), RFC 2822 email
dates, Unix `date` output (`Tue Nov 14 22:13:20 UTC 2023`), slash dates, dotted
dates, and month-name dates like `January 1, 1970` or `14-Nov-2023`. Relative
words such as `now` are not supported. Input can be up to 1,000 characters.

</details>

<details>
<summary>Why do I get four timestamps back for one date?</summary>

Date-to-timestamp conversion always returns the epoch value in all four units —
seconds, milliseconds, microseconds, and nanoseconds — so you can paste the right
one into whatever API you're working with without multiplying by hand.

</details>
