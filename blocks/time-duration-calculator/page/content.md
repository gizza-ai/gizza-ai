## How to use it

Type what you want to calculate:

| You want | Write |
| --- | --- |
| A sum of durations | `7:45 + 8:30 - 0:30`, or one per line, or `7:45, 8:30, 6:50` |
| A multiple or a part | `2:30 × 3` or `7:30 ÷ 4` (also `*`, `x` and `/`) |
| The time between two clock times | `9:15 PM to 6:40 AM` or `9:00 to 17:30 - 30 min` |
| A later or earlier clock time | `22:30 + 3 h 45 min`, `7:00 AM - 90 min` or `2 h + 9 PM` |

The result shows h:mm:ss, decimal hours, total minutes and total seconds. Below it you see how each value was read. If a hyphen, a colon or the first value can have two meanings, a note says which one was used, or you are asked to write it in another way.

## Example

You worked 7:45, 8:30 and 6:50 hours on three days:

- The minutes add up to 45 + 30 + 50 = 125, which is 2 hours and 5 minutes.
- The hours add up to 7 + 8 + 6 = 21.
- Together that is 23:05, or 23.0833 decimal hours.

## What you can type

- **Durations:** `1:30`, `1:23:45`, `2h 15m`, `1 h 30 min and 15 s`, `90 min`, `1.5 h`, `7h45`, `1 day` and `2 weeks`. They can be longer than 24 hours, such as `27:15`. A day counts as 24 hours and a week as 7 days.
- **Clock times:** `17:30`, `1730`, `9 PM`, `7.45pm`, `noon` and `midnight`. They go from 0:00 to 23:59. `24:00` is accepted as the end of a range. 12 AM is midnight and 12 PM is noon.
- **A number with a point and no unit** is decimal hours: `1.30` is 1 h 18 min, not 1:30. A whole number without a unit, such as `90`, is an error.
- **One colon** means hours and minutes. Choose mm:ss as the colon format if `1:30` is 1 minute 30 seconds.
- **A day name** can stand at the start of a line, as in `Mon 9:00-17:30`. It is not used in the calculation.
- **× and ÷** are calculated before + and −. You can multiply or divide only by a plain number.

## Range or subtraction?

Write `to` for a range, and put spaces around `-` to subtract a duration. In the Auto mode:

- `9:00-17:30` without spaces is a range if the second time is later. If it is earlier, as in `22:00-06:00`, you are asked to write it in another way.
- `9:00 - 17:30` with spaces is a range only if the second time is later and a range in the text ends at 12:00 or later, or the text has other ranges. Otherwise it is a subtraction.
- `9am-5pm` and `0900 - 1730` are ranges, with or without spaces. If the second time is earlier, as in `5:30 PM - 9:00 AM`, it can be the time until the next morning (15:30) or the time since 9:00 AM (8:30), so you are asked to write the start first, with `to`.
- `22:30 + 3 h` starts with a clock time, because the first value is 12:00 or later and the others have units. `22:30 + 3:45` is a sum of durations.

You can also choose the kind yourself. In the Durations mode every `-` subtracts. In the Between mode every line needs a start and an end, and an earlier end is on the next day (if both times are from 1:00 to 12:59, you are asked which half of the day is meant); a line such as `-0:30` takes off a break. In the Clock mode the first value, or the one with AM or PM, is a clock time and the rest are durations.

## Limits

- At most 20,000 characters, 1000 values, 50 signs × and ÷, 15 characters per number, and 1,000,000,000,000 seconds.
- The calculation is exact. Times are shown to 0.001 second, decimal hours and minutes to 4 decimals (6 for values below 0.1).
- Brackets, dates, labels and remarks are not accepted. Write `1.5 h`, not `1,5 h`, and `1500 min`, not `1,500 min`.
- It does not know time zones, summer time or pay. In a night when the clocks change, the real time between two clock times is an hour more or less.

## Questions

<details>
<summary>How do I calculate the hours between two times over midnight?</summary>

Write the start first: `22:00 to 6:00` gives 8 hours. If the end is earlier than the start, it is taken as the next day. A range is never longer than 24 hours.

</details>

<details>
<summary>Why is 9:00 to 5:00 an error?</summary>

It can mean 9 AM to 5 PM (8 hours) or 9 AM to 5 AM the next day (20 hours). Write `9:00 to 17:00`, or add AM and PM to both times.

</details>

<details>
<summary>How do I get the hours between 9:00 AM and 5:30 PM?</summary>

Write the start first: `9:00 AM to 5:30 PM` gives 8:30. The other way round, `5:30 PM to 9:00 AM` is the time until the next morning, 15:30.

</details>

<details>
<summary>How do I turn minutes into decimal hours?</summary>

Divide them by 60. So 1:30 is 1.5 hours, and 7:45 is 7.75 hours. Type a single duration here to see it in decimal hours, minutes and seconds.

</details>

<details>
<summary>Can I add up several work shifts with breaks?</summary>

Yes. Put each shift on its own line, such as `9:00 to 17:30 - 0:30`. The result is the sum of all lines.

</details>

<details>
<summary>What does a negative result mean?</summary>

You subtracted more than there was: `0:30 - 1:45` is -1:15. It is not turned into a clock time. To go back from a clock time, use the Clock mode: `0:30 - 1:45` is then 22:45 the day before.

</details>
