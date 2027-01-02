## How to use it

1. Write or paste one duration per line.
2. An ISO 8601 duration, such as `PT36H`, is shown in words, in seconds, as d:hh:mm:ss and in its normalised form, `P1DT12H`.
3. Plain text, such as `1h 30m`, `90 min`, `1:30:00` or `5400` (seconds), is written as an ISO 8601 duration.
4. With more than one line you also get the sum. A line that cannot be read gets its own error, and then there is no sum.

## How an ISO 8601 duration is built

`P` starts it. Then come the parts, from large to small, each a number with a letter. A `T` stands in front of the hours, minutes and seconds.

| Part | Letter | Example |
|---|---|---|
| Years | Y | `P1Y` |
| Months | M, before the T | `P5M` |
| Weeks | W | `P2W` |
| Days | D | `P3D` |
| Hours | H, after the T | `PT4H` |
| Minutes | M, after the T | `PT5M` |
| Seconds | S, after the T | `PT6S` |

`P1Y2M3DT4H5M6S` is the same as `P0001-02-03T04:05:06`. In that second form months go up to 12, days to 30, hours to 24, and minutes and seconds to 60.

## Worked example

`PT36H` is 36 hours.

- Seconds: 36 × 3600 = 129,600
- Days: 36 ÷ 24 = 1, with 12 hours left
- Normalised: `P1DT12H`, or 1:12:00:00

## Months and years

They have no fixed length, so there is no total in seconds. You get the range instead: `P1M` is 28 to 31 days, `P2M` is 59 to 62 days and `P1Y` is 365 or 366 days. Twelve months become a year, but days never become months. A fraction of a month, such as `P0.5M`, has no agreed number of days, so it gets no range.

## Input that can mean two things

- **P5M** is five months and **PT5M** is five minutes. A note reminds you.
- **5m** is read as minutes, with a note. **5M** and **1y 3m** are errors: write `min` or `mo`.
- **1:30** is an error. Write `1:30:00` for an hour and a half, or `1m 30s`.
- **90** without a unit is seconds, with a note.
- **PT1,500S** is 1.5 seconds, because a comma is a decimal mark in ISO 8601. In plain text, `1,500 s` is 1500 seconds. Both get a note. `2000,000 s` and `1 500 s` are errors.
- **1.30 h** is 1.3 hours, so 1 hour 18 minutes, with a note.
- **1:02:03:04** is read as days, hours, minutes and seconds, with a note.
- **-1h 30m** is minus one and a half hours: the minus counts for everything.

## Limits

- At most 500 durations, 50,000 characters, and 200 characters per line. Numbers have at most 10 digits before the decimal mark and 17 after it.
- Only the last part of an ISO 8601 duration can have a decimal fraction: `PT1H30.5M`, not `PT1.5H30M`.
- Small letters, weeks together with other parts (`P1W2D`) and a sign in front (`-PT1H`) are accepted with a note. Other programs can refuse them. A sign inside, as in `PT-1H`, is an error.
- A day is counted as 24 hours.
- It does not read dates, intervals with a `/` or repeating intervals. To add a duration to a date, use [date add and subtract](/tools/date-add-subtract/). For the time between two dates, use [date difference](/tools/date-diff/).

## FAQ

<details>
<summary>What does PT mean?</summary>

`P` stands for period and marks a duration. `T` marks the start of the time part. `PT1H30M` has no years, months or days, so the `T` follows directly: 1 hour and 30 minutes.

</details>

<details>
<summary>Why is P1H wrong?</summary>

Hours, minutes and seconds need the `T` in front of them, also if there are no days. Write `PT1H`. Without the T, an M could be months or minutes.

</details>

<details>
<summary>Is P1D the same as PT24H?</summary>

Here it is, and on most days. On the day when clocks go forward or back, a day has 23 or 25 hours. `P1D` added to a local time then gives the same time on the next day, and `PT24H` does not.

</details>

<details>
<summary>How do I write zero?</summary>

`PT0S` or `P0D`. Both are valid. `P` or `PT` alone is not.

</details>

<details>
<summary>Can I mix weeks and days?</summary>

ISO 8601-1 has weeks only alone, as in `P2W`. `P1W2D` is an extension from ISO 8601-2 that some programs do not know. The normalised form, `P9D`, is always safe.

</details>

<details>
<summary>Can I subtract a duration?</summary>

Yes. Put it on its own line with a minus: `PT8H` and `-PT45M` add up to `PT7H15M`.

</details>
