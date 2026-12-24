## About this tool

**Date Add & Subtract Calculator** shifts a date or datetime forward or backward by any combination of years, months, weeks, days, hours, minutes and seconds, and tells you exactly where you land. Use it for deadlines, notice periods, contract end dates, due dates, trial expiries, renewal dates, or "what date is 90 days from today".

Enter a start date, pick **Add** or **Subtract**, fill in the units you care about, and run. The result includes the shifted date and time, the weekday, whether it falls on one of your **Weekend days**, the ISO week, the day of the year, the total calendar days moved, the Unix timestamp, and a plain-English summary of the whole calculation.

### Start dates it accepts

The date field is forgiving. It reads `YYYY-MM-DD`, `YYYYMMDD`, `YYYY/MM/DD`, `MM/DD/YYYY`, `DD.MM.YYYY`, month-name forms such as `19 June 2026`, `June 19, 2026`, `5th March 2025` or `Wednesday, 5 March 2025`, and the keywords `today`, `tomorrow`, `yesterday` and `now`. The first three mean midnight; `now` is the current time when you add or subtract hours, minutes or seconds, and otherwise the same as `today`. Slash dates are month first, so `03/04/2025` is 4 March; write 3 April as `03.04.2025` or `2025-04-03`. Dates with dashes put the year first, so `25-12-2026` and `1-Jan-2025` are rejected with a hint. A weekday that does not match the date is reported as an error. An empty field means today.

Any of these dates, apart from the keywords, can be followed by a time: `2026-06-19T08:30`, `2026-06-19 08:30:00`, `06/19/2026 10:30` or `2025-01-05 2:30 PM`. The time needs minutes, so write `8:00 PM` rather than `8pm`. Seconds run from 00 to 59, and fractions of a second are dropped. The year needs four digits: `12/25/24` is rejected, because short forms like `1/2/24` can mean several different dates. A date-only input is treated as midnight, and the result is printed without a clock unless a time component is involved.

### How the units are applied

Order matters, and this tool applies units the way calendars actually work:

1. **Years and months first.** Years fold into months, then the calendar month is shifted and the day-of-month is clamped to the end of the target month. Jan 31 plus one month is Feb 28 (Feb 29 in a leap year), not Mar 3.
2. **Weeks and days next.** Weeks are seven day-steps. In business-day mode those steps count working days only, so one week means seven working days, not five.
3. **Hours, minutes and seconds last**, as a plain duration on top of the resulting date.

All unit fields take whole numbers, positive or negative. Half units are rejected on purpose — use a smaller unit instead, for example `36` hours rather than `1.5` days. The direction comes from the **Operation** field, so a negative value inside a **Subtract** run moves forward again, and the summary words it that way.

### Business-day mode

Turn on **Count working days only** to step over the weekend (Saturday and Sunday unless you change **Weekend days**), and list dates in **Holidays to skip** to exclude those too. Listing holidays switches on business-day mode by itself, even with weekend skipping off. In this mode:

- Day and week steps advance only across working days, so `+10 days` means ten working days.
- If there are no day or week steps and the date is a weekend or holiday, it rolls to the nearest working day in the direction of travel, and the summary says so. With every unit at zero, **Subtract** gives the last working day on or before the date and **Add** the first one on or after it.
- Hours, minutes and seconds are added after that as plain clock time, so Friday 22:00 plus five hours is still Saturday 03:00. The roll comes first even when they are the only units: Sunday 10:00 minus 11 hours starts from Friday 10:00 and gives Thursday 23:00. For a plain clock offset, leave **Count working days only** off and the holiday list empty.
- The output reports `business_days_moved` (the working-day steps requested) alongside `calendar_days_moved` (the real distance on the calendar) and `skipped_days` (how many non-working days were stepped over).

Holidays accept the same date-only formats as the start date and can be separated by commas, semicolons or newlines — spaces are not separators, so `4 July 2026` stays a single entry, but a date with a comma inside it, such as `July 4, 2026`, does not work here, and neither does a date with a time. Duplicates are ignored.

### Worked example

Start `2026-12-18`, **Add**, `15` days, working days only, holidays `2026-12-25, 2026-12-26, 2027-01-01`. Fifteen working-day steps from a Friday skip four weekends and two of the three holidays, because 26 December 2026 is a Saturday and already part of a weekend. That makes ten skipped days, so the result is 25 calendar days away: Tuesday, 12 January 2027. The summary line reads back the whole calculation in words, and `skipped_days` shows the ten days that were stepped over without being counted.

CLI example:

```bash
gizza tool date-add-subtract date=2026-12-18 operation=add days=15 skip_weekends=true holidays="2026-12-25, 2026-12-26, 2027-01-01"
```

On the command line, `operation` also understands `plus`, `+`, `after` and `forward` for `add`, and `sub`, `minus`, `-`, `before`, `back` and `ago` for `subtract`.

### Limits and edge cases

Each unit has a generous cap (10,000 years, 120,000 months, 520,000 weeks, 3,650,000 days, and correspondingly large hour/minute/second values), and results outside the supported calendar range are reported as an error rather than silently wrapping. Business-day mode walks day by day, so it is capped at 200,000 working-day steps per run — turn weekend and holiday skipping off for spans larger than that. At most 1,000 holiday dates are accepted. All arithmetic is calendar arithmetic on the date you type: there is no timezone conversion and no daylight-saving adjustment, so a datetime in, out, and the hours added between them are all in the same implied zone. If the start ends in `Z` or an offset such as `+02:00`, the clock time is kept as written and only `result_unix` uses the offset; without one, `result_unix` reads the time as UTC. `today` is the current date on your device here, and the UTC date in the command-line tool; `now` follows the same clock, and its `result_unix` is the true timestamp. Years above 9999 are written with a plus sign, as in `+10000-01-01`. Years before 0001 follow ISO 8601, where `0000` is 1 BC and `-0975` is 976 BC; the long date and the summary use the BC form, on today's Gregorian calendar extended backwards.

## FAQ

<details>
<summary>What date is 30, 60 or 90 days from today?</summary>

Type `today` in the start field, leave **Operation** on **Add**, and put `30`, `60` or `90` in the **Days** field. The result gives the calendar date, its weekday and its ISO week. Use **Subtract** with the same numbers for 30, 60 or 90 days ago.

</details>

<details>
<summary>How does it handle adding a month to the 31st?</summary>

Months are calendar months, and the day-of-month is clamped to the last valid day of the target month. So `2026-01-31` plus one month is `2026-02-28`, and plus three months is `2026-04-30`. Clamping is not reversed on the way back: adding a month and then subtracting a month can land on a different day than you started on, which is normal calendar behaviour rather than a rounding bug.

</details>

<details>
<summary>How do I count business days instead of calendar days?</summary>

Turn on **Count working days only**. Day and week steps then advance across working days only (Monday–Friday unless you change **Weekend days**), so `+10 days` means ten working days and one week means seven. For the usual five-day business week, enter `5` days. The output shows both `business_days_moved` and the real `calendar_days_moved`.

</details>

<details>
<summary>Can I exclude public holidays too?</summary>

Yes. List them in **Holidays to skip**, separated by commas, semicolons or newlines — for example `2026-12-25, 2026-12-26, 2027-01-01`. Each entry accepts the same date-only formats as the start field. Adding any holiday enables business-day mode on its own, so you can skip holidays with or without weekend skipping.

</details>

<details>
<summary>Why does it reject 1.5 days or 2.5 months?</summary>

Every unit must be a whole number, because a fractional month or business day has no single correct meaning on a calendar. Express the remainder in a smaller unit instead: `36` hours rather than `1.5` days, or `2` months and `15` days rather than `2.5` months.

</details>

<details>
<summary>Does it handle leap years and times of day?</summary>

Yes. Leap days are real calendar days, so a span crossing 29 February counts it, and `2024-02-29` plus one year clamps to `2025-02-28`. If your start value includes a time, hours, minutes and seconds are applied after the date math and can roll the result onto the previous or next day; the output then reports both `result_date` and `result_time`.

</details>

<details>
<summary>Is my data sent anywhere?</summary>

No. The calculation runs as WebAssembly inside your browser tab. The dates and holiday lists you enter are never uploaded, so the tool works offline once the page has loaded.

</details>
