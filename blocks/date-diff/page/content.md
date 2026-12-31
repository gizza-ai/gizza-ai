## About the date difference calculator

This tool measures the exact span between two points in time. Enter a **start**
and an **end** date (or datetime) and it returns the duration two ways:

- **Calendar breakdown** — years, months, days, hours, minutes and seconds,
  with each unit being the remainder after the larger ones. This is the natural
  "2 years, 3 months and 5 days" form, and it accounts for the fact that months
  have different lengths and some years are leap years.
- **Flat totals** — the whole span expressed in a single unit: total weeks,
  total days, total hours, total minutes and total seconds.

Everything runs locally in your browser. Nothing is uploaded to a server, and it
works offline.

### Accepted formats

You can mix and match these on either field:

- `2024-01-31` (date only — treated as midnight)
- `2024-01-31T08:30:00` or `2024-01-31 08:30:00` (date and time)
- `2024-01-31T08:30:00Z` or `...+02:00` (RFC-3339 — when both dates have
  an offset they are compared as real instants)
- `2024/01/31`, `01/31/2024` (US month/day/year), and `31.01.2024`

Write the year with four digits: `1/31/24` is rejected, because the century would
be a guess. Seconds can have a fraction (`08:30:00.250`). The summary keeps it;
the numeric fields are whole units, rounded down.

### How the breakdown is computed

Calendar units are counted by stepping the calendar forward, not by dividing a
number of seconds. That means going from **Jan 31** to **Mar 31** is exactly
**2 months** (not "2 months and a few days"), and a span crossing **Feb 29** in a
leap year counts that extra day correctly.

### FAQ

<details>
<summary>Does it handle time zones?</summary>

Yes, when both timestamps carry an offset (`Z` or `+02:00`): `12:00-07:00` and
`12:00+02:00` on the same day are 9 hours apart. If only one has an offset, there
is nothing to convert the other from, so both are compared as wall-clock values.
With two offsets, `from` and `to` are both shown in the start date's offset.

</details>

<details>
<summary>Does the order of the dates matter?</summary>

No. If you put the later date first, the magnitude
is still reported as a positive duration, and the result is flagged so you know
the end was before the start.

</details>

<details>
<summary>What's the difference between the breakdown and the totals?</summary>

The breakdown
mixes units (years + months + days …); the totals each express the entire span in
one unit, rounded down. For example, from 1 to 9 January the breakdown is "8 days"
(it has no weeks), while the totals are 8 days or 1 week.

</details>

<details>
<summary>Are leap seconds counted?</summary>

No. Every day has 86,400 seconds, as in Unix time, and a time ending in `:60` is
rejected.

</details>
