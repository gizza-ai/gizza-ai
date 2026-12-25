## About this tool

This calculator counts the business days (working days) between two dates. It leaves out the weekend and the holidays you list, and shows how the number comes about: calendar days, less weekend days, less holidays.

**Both dates are counted** if they are working days, as in `NETWORKDAYS` in Excel and Google Sheets. So Monday to Friday of the same week is 5 business days. Many online calculators leave out the end date and give 4. Use **Which of these two dates to count** to choose:

| Choice | Monday to Friday | Use it for |
| --- | --- | --- |
| Both | 5 | Days worked in a period, leave, invoices |
| The start date, not the end date | 4 | Matching calculators that leave out the end date |
| The end date, not the start date | 4 | Working days that have passed since a date |
| Neither | 3 | Full days between two events |

### Worked example

From Friday, 18 December 2026 to Friday, 15 January 2027, with the holidays `2026-12-25, 2026-12-26, 2027-01-01`:

- 29 calendar days, counting both dates
- less 8 Saturdays and Sundays
- less 2 holidays
- **19 business days**

There are three holidays in the list, but 26 December 2026 is a Saturday. It is already left out as a weekend day, so it is not subtracted a second time.

### Weekend

Pick a common weekend, or enter any **other days off**. Write the names of the days off, not of the days worked: `Wed, Sun` or `Fri to Sun`. The pattern of `NETWORKDAYS.INTL` works too: seven digits from Monday to Sunday, with `1` for a day off, so `0010001` is Wednesday and Sunday. `wed-sun` is refused, because it could mean two days or five. So are Excel's weekend numbers, such as `7` or `11`.

### Holidays

Only the dates in your list are subtracted. **No public holidays are built in**, so without a list they count as business days. Separate the dates with commas, semicolons or new lines, up to 1,000 dates and 50,000 characters. Each one needs its year. Names of holidays and ranges of dates are refused, so for a week of leave, list each day.

If a holiday on a weekend gives you another day off, such as the Monday after it, add that date to the list as well.

### Dates it understands

Holidays, and dates in links or on the command line, can be written as `2026-01-05`, `20260105`, `5 January 2026` or `Jan 5, 2026`, with English month names. The year needs four digits, from 1583 to 9999. `13/1/2026` is accepted, but `3/4/2026` is refused, because it could be March or April. Dates with dots are read day first: `3.4.2026` is 3 April. A time of day after a date is ignored, without converting time zones. Links and commands also accept `today`, `tomorrow` and `yesterday` as start or end date: by the date of your device on this page, and by the UTC date on the command line.

## FAQ

<details>
<summary>Is the end date included?</summary>

Yes, by default both the start date and the end date count, if they are working days. The result says so. To leave one or both out, change **Which of these two dates to count**.

</details>

<details>
<summary>Is the result the same as NETWORKDAYS in Excel?</summary>

Yes, with both dates counted. `=NETWORKDAYS(A1,B1)` matches the weekend Saturday and Sunday, and `NETWORKDAYS.INTL` matches the other weekends. If the end date is before the start date, the count is negative, also as in Excel. Only dates before March 1900 can differ, because Excel treats 1900 as a leap year.

</details>

<details>
<summary>How many business days are there in a year?</summary>

A year has 260 to 262 weekdays from Monday to Friday, before holidays. 2026 has 261. Enter 1 January and 31 December with your public holidays to get the number for your country.

</details>

<details>
<summary>Why are public holidays not filled in?</summary>

They differ by country, region and employer, and governments change them. A built-in list that is wrong by one day gives a wrong count without a warning. With your own list, the result shows which dates were subtracted, which fell on a weekend, and which are outside your dates.

</details>

<details>
<summary>What happens if I list a holiday twice, or one on a weekend?</summary>

It makes no difference to the count. A repeated date is used once, and a holiday on a weekend is not subtracted again. The result has a note for both.

</details>

<details>
<summary>Can I find the date that is 10 business days from now?</summary>

Not with this tool, which counts the days between two dates you know. Use [date-add-subtract](/tools/date-add-subtract/) for that.

</details>

<details>
<summary>Are my dates uploaded?</summary>

No. The page counts the days in your browser and sends your dates nowhere.

</details>
