## Examples

| Ranges | Result |
|---|---|
| `2026-01-05 to 2026-01-10` and `2026-01-08 to 2026-01-15` | Overlap for 3 days: 8 to 10 January |
| `2026-01-05 to 2026-01-10` and `2026-01-14 to 2026-01-20` | No overlap, a gap of 3 days: 11 to 13 January |
| `2026-01-05 09:00 to 10:00` and `2026-01-05 10:00 to 11:00` | No overlap and no gap |
| `2026-07-04 to 2026-07-11` and `2026-07-11 to 2026-07-18`, end does not count | No overlap: one guest leaves, the next arrives |

With a list, you get every pair that overlaps, the part that all ranges share, the merged ranges and the gaps between them:

```
Design, 2026-03-02, 2026-03-20
Build, 2026-03-16, 2026-04-17
Test, 2026-04-13, 2026-04-30
Launch, 2026-05-04, 2026-05-08
```

Design and Build share 16 to 20 March (5 days). Build and Test share 13 to 17 April (5 days). Nothing is planned from 1 to 3 May.

## Does the end count?

Two ranges that only touch overlap under one rule and not under the other, so the tool shows which rule it used.

| Choice | 5 to 7 January | Until 10:00 and from 10:00 |
|---|---|---|
| End days count, end times do not | 3 days | No overlap |
| End days and end times count | 3 days | They share that one moment |
| Neither counts | 2 days (2 nights) | No overlap |

If the answer would be different with another choice, a note says so.

## How it is calculated

- **Overlap:** from the later start to the earlier end. In a spreadsheet, with end days counted: `=MAX(MIN(end1,end2)-MAX(start1,start2)+1,0)`.
- **Gap:** from the earlier end to the later start.
- **Merged ranges:** ranges that overlap, or where one starts right after the other ends, are joined.
- **Relation:** one of the thirteen relations of Allen's interval algebra, such as before, meets, overlaps, during or equals. Ranges are compared as stretches of time, so 1 to 5 January meets 6 to 10 January if end days count.

## What you can enter

- **One range per line**, or separated by semicolons: an optional name, a comma, the start and the end. Columns from a spreadsheet work too. Put `to`, a comma or a slash between start and end.
- **Dates:** `2026-01-05`, `5 Jan 2026` or `January 5, 2026`, always with a year of four digits. For a single day, write its date twice.
- **Times:** `2026-01-05 09:00`, `2026-01-05T09:00` or `2026-01-05 9:00 am`. An end time without a date is on the day of the start. Without am or pm, times are read with 24 hours.
- **UTC offsets:** `Z` or `+01:00`, on all times or on none. Times with offsets are compared as real moments and shown at the first offset.
- **Whole dates and times together:** a whole date runs from midnight to midnight. If there are offsets, it is a day at that offset.

### If something can be read in two ways

- **03/04/2026** is an error until you choose day first or month first. `25/12/2026` has only one meaning. Dates with dots, such as `03.04.2026`, are read day first, with a note.
- **09:00-05:00** means five hours behind UTC, not nine to five. Put `to` before an end time.
- **2:00 to 4:00 pm** is an error, because 2:00 could be at night. Write am or pm at every time.
- **Two dates with "and"**, or four dates with only commas, are an error. Use `to`.
- **An end before the start** is an error. It is not swapped for you.

## Limits

- 2 to 200 ranges, 50,000 characters, and 100 characters per name. At most 500 overlapping pairs are listed, but all are counted.
- Years from 1583 to 9999. Times can have up to 9 decimals of a second. Leap seconds (`23:59:60`) are not supported.
- Time zone names such as `EST` or `Europe/Paris` are not supported. Times without an offset are compared as written, without clock changes.

## FAQ

<details>
<summary>Do two bookings overlap if one ends on the day the other starts?</summary>

If both use that day, yes: they share one day. If the first guest leaves before the next one arrives, as in a hotel, choose that the end does not count, and they do not overlap.

</details>

<details>
<summary>Why does my meeting until 10:00 not clash with one from 10:00?</summary>

An end time is the moment when a range is over, so the two only touch. Choose that end times count if sharing that one moment is a problem for you.

</details>

<details>
<summary>Should I write 23:59 as the end of a day?</summary>

Better not. The last minute is then missing, which can show as a gap of one minute. Write `24:00`, or leave the times out to use whole days.

</details>

<details>
<summary>Can I find when everyone is away or busy at the same time?</summary>

Yes. Enter one range per person. If there is a part that all ranges share, it is shown in the first lines of the result.

</details>

<details>
<summary>Can I compare calendars?</summary>

This tool compares ranges that you type or paste. It does not read calendar files and does not know about repeating events.

</details>
