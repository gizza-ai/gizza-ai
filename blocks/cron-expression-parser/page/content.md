## What it shows

The result starts with a sentence that says when the job runs. Below it is each field as it was read, with every value it matches. If the schedule may not do what it seems to say, there is a warning. For example, `*/15 9-17 * * MON-FRI` gives:

```
Every 15 minutes from 09:00 through 17:45, Monday through Friday

minute        */15     0, 15, 30, 45
hour          9-17     9, 10, 11, 12, 13, 14, 15, 16, 17
day of month  *        every value, 1-31
month         *        every value, 1-12 or JAN-DEC
day of week   MON-FRI  Monday, Tuesday, Wednesday, Thursday, Friday
```

To list the dates and times of the next runs, use the [cron next run times](/tools/cron-next-runs/) tool.

## Cron syntax

| Field | Values |
| --- | --- |
| minute | 0-59 |
| hour | 0-23 |
| day of month | 1-31 |
| month | 1-12 or JAN-DEC |
| day of week | 0-7 or SUN-SAT; 0 and 7 are both Sunday |

- `*` matches every value.
- `1,15` is a list and `9-17` is a range that includes both ends.
- `*/15` is every 15th value from the lowest one, and `10-50/5` steps through a range.
- `@hourly`, `@daily` (or `@midnight`), `@weekly`, `@monthly` and `@yearly` (or `@annually`) stand for a full expression.
- With 6 fields, the first one is read as seconds, and a warning says so.

## Common mistakes

| Expression | What it does |
| --- | --- |
| `* 5 * * *` | Runs 60 times, every minute from 05:00 through 05:59. Once at 05:00 is `0 5 * * *`. |
| `*/90 * * * *` | Runs every hour, not every 90 minutes. A step cannot go past the end of its field. |
| `0 0 */7 * *` | Runs on days 1, 8, 15, 22 and 29 and starts again each month. Once a week is `0 0 * * MON`. |
| `0 0 31 * *` | Skips the months without a 31st. It does not move to the last day of the month. |
| `0 0 30 2 *` | Never runs. |

## Limits

- One expression at a time, at most 1000 characters. A command after the 5 fields is ignored, and the result says so.
- `5/15` is read as `5-59/15` with a warning, because Linux cron refuses a step after a single value.
- `FRI-SUN` is read as `5-7`. Other ranges that run backwards, such as `22-6`, are an error that shows how to write them.
- `?`, `L`, `W`, `#` and a year field (Quartz, AWS EventBridge), `H` (Jenkins), `~`, `@reboot`, `@every` and `CRON_TZ=` are not read. The error says what they are.

## FAQ

<details>
<summary>What happens if day of month and day of week are both set?</summary>

Cron runs on days that match **either** one. `0 0 13 * FRI` runs on every 13th and on every Friday, not only on Friday the 13th. There is an exception: if one of the two starts with `*`, as in `0 0 */2 * MON`, Linux cron needs **both** to match. The manual page does not mention this. Some other schedulers, such as Kubernetes CronJobs, treat `*/2` as a normal set field, and Spring always needs both. The result says which rule was used.

</details>

<details>
<summary>Which time zone are the times in?</summary>

The time zone of the server or service that runs the job. This tool does not convert times. On days when the clocks change, a time such as 02:30 can be skipped or happen twice.

</details>

<details>
<summary>Why does my 6-field expression look wrong?</summary>

Some schedulers put seconds first, and this tool reads 6 fields that way. AWS EventBridge puts a year last instead. A normal crontab has 5 fields, so its 6th part is the start of the command.

</details>

<details>
<summary>How do I run a job on the last day of the month?</summary>

Crontab has no field value for it, and `L` works only in Quartz and similar schedulers. A common way is to run on days `28-31` and let the command check if tomorrow is the 1st.

</details>

<details>
<summary>Are weekday numbers the same everywhere?</summary>

No. In cron, 0 and 7 are Sunday and 1 is Monday. Quartz and AWS EventBridge count from 1 for Sunday, so 5 is Friday in cron and Thursday there. Names such as `FRI` avoid the difference.

</details>
