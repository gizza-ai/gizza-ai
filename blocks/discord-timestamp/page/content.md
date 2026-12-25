## Example

`2027-03-10 14:00` in the time zone `America/New_York` is `<t:1804705200:F>`. Paste that code into a Discord message. A reader in New York sees 14:00 on March 10, a reader in London 19:00, and a reader in Tokyo 04:00 on March 11.

## The 9 styles

The letter after the number sets the style. Capitals matter: `t` and `T` are different.

| Code | Shows, for example |
|---|---|
| `<t:1618953630:F>` | Tuesday, April 20, 2021 at 16:20 |
| `<t:1618953630:f>` | April 20, 2021 at 16:20 |
| `<t:1618953630:D>` | April 20, 2021 |
| `<t:1618953630:d>` | 20/04/2021 |
| `<t:1618953630:T>` | 16:20:30 |
| `<t:1618953630:t>` | 16:20 |
| `<t:1618953630:S>` | 20/04/2021, 16:20:30 |
| `<t:1618953630:s>` | 20/04/2021, 16:20 |
| `<t:1618953630:R>` | the time from now, in words such as "3 days ago" or "in 2 hours" |

A code without a letter, `<t:1618953630>`, looks like style `f`. Style `R` is the countdown.

These examples, and those in the result, have the format of Discord's documentation. Your readers see the format of their own language and settings, for example a 12-hour clock or the month first. The relative time in the result is rounded and counts from the moment you made the code.

## What you can enter

- **A date and time:** `2027-03-10 14:00`, `10 March 2027 2:00 PM`, `March 10, 2027 at 2pm` or `tomorrow at 8 PM`. Month names must be in English.
- **A time from now:** `now`, `in 2 hours`, `+1h30m` or `3 days ago`, in whole weeks, days, hours, minutes and seconds. Days go by the calendar, so `in 1 day` is the same time tomorrow.
- **A Unix timestamp:** `1618953630` in seconds. Numbers from 100000000000 on are read as milliseconds. Write a short number as `unix 86400`.
- **An existing code:** `<t:1618953630:R>`, to see its date and copy the other styles.

The time zone starts as the one of your device. Choose another if the time is from somewhere else, as a place such as `Europe/London` or an offset such as `UTC+2`. Places include summer time. An offset written after the time, as in `2027-03-10 14:00-05:00`, comes first.

### If something can be read in two ways

- **Day and month:** `03/04/2027` is an error that shows both dates. Write the year first.
- **Time zone abbreviations:** EST, CST or IST have several meanings, so they are not accepted.
- **Days of the week:** `next Friday` is an error that shows the two possible dates.
- **Start and end:** `9:00-11:00` is an error, because one code holds one moment. If `-11:00` is the UTC offset, write `9:00 UTC-11:00` after the date.
- **Today and tomorrow:** these are the days in the time zone of the time. `tomorrow 14:00 Asia/Tokyo` is tomorrow in Tokyo.
- **No time of day:** 00:00 at the start of the day is used, with a note.
- **8:00:** a time without AM or PM is on the 24-hour clock, so this is the morning.
- **When the clocks change:** a time that is skipped in spring is an error. A time that happens twice in autumn is read as the first one, and a note has the code of the second.

## Limits

- One moment at a time, at most 200 characters. For a start and an end, make two codes.
- Years 1600 to 9998.
- Discord codes have whole seconds. Fractions are dropped.
- Time zones follow the IANA database, release 2026f. Changes that countries announced later are not included.

## FAQ

<details>
<summary>How do I make a countdown in Discord?</summary>

Use the style `R`. Discord then shows a text such as "in 2 hours" and updates it, and after the moment has passed it shows "5 minutes ago". For a countdown together with the exact time, put two codes in your message: `<t:1804705200:F>` and `<t:1804705200:R>`.

</details>

<details>
<summary>Why do I see the code and not the date?</summary>

Check that the code is complete, with `<t:` at the start and `>` at the end, and that it is not between backticks, because Discord does not change text in code blocks.

</details>

<details>
<summary>Why does my code show the wrong time?</summary>

The time zone is the most common reason. It must be the zone in which you wrote the time, not the zone of your readers. Another reason is a number in milliseconds: Discord reads it as seconds, thousands of years away. Paste your code above to check it.

</details>

<details>
<summary>Do I have to change the code for readers in other countries?</summary>

No. The code holds one moment, and Discord shows it to each reader in the time zone of their device.

</details>

<details>
<summary>What is the number in the code?</summary>

A Unix timestamp: the seconds since 1 January 1970, 00:00 UTC. Dates before that have a negative number.

</details>
