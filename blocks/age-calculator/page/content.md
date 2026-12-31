## About the age calculator

This tool works out your **exact age** from your date of birth. Enter your
**date of birth** and, optionally, an **as-of date** (it uses today if you leave
it blank). It then reports your age several ways:

- **Calendar breakdown** — your age as years, months and days, where each unit
  is the remainder after the larger ones. This is the natural "26 years, 5 months
  and 7 days" form, and it accounts for months having different lengths and for
  leap years.
- **Flat totals** — your whole age expressed in a single unit: total months,
  total weeks, total days, total hours, total minutes and total seconds lived.
  Hours, minutes and seconds count whole days of 24 hours.
- **The weekday you were born on** — e.g. Thursday.
- **Your next birthday** — the date and a countdown of days until it.
- **Your zodiac sign** — the Western (tropical) sun sign for your birth date.
- **Your Chinese zodiac animal** — the animal of the Chinese year you were born
  in, which starts at Chinese New Year and not on 1 January.
- **Your generation** — a label such as Millennial or Generation X, based on your
  birth year.

Everything runs locally in your browser. Nothing is uploaded to a server, and it
works offline.

### Accepted formats

You can use any of these for either field. Write the year with four digits, from
0001 to 9999:

- `2000-06-22` (date only)
- `2000-06-22T08:30:00` or `2000-06-22 08:30:00` (the time is ignored)
- `2000-06-22T08:30:00Z` or `...+02:00` (RFC-3339 — the offset is dropped)
- `2000/06/22`, `06/22/2000` (US month/day/year), and `22.06.2000`
  (day.month.year)

Slash dates are always read month first, so `05/04/1990` is 4 May. If you write
the day first, use dots or `YYYY-MM-DD`.

### How age is computed

Age is counted by stepping the calendar forward, not by dividing a number of
seconds. So if you were born on the 31st, a month later (in a shorter month) is
still counted as a full month, and a span crossing **Feb 29** in a leap year is
handled correctly.

### FAQ

<details>
<summary>How is age in months and days calculated?</summary>

First whole years are counted (you only gain a year once your birthday has passed), then whole months past that, then the leftover days — so the breakdown always sums back to your birthdate.

</details>

<details>
<summary>What happens with a Feb 29 birthday?</summary>

In years that are not leap years your birthday is treated as Feb 28 for counting purposes, and the next-birthday date falls back to Feb 28 too. Some countries use March 1 instead for legal purposes, so check the local rule if the exact day matters.

</details>

<details>
<summary>Why is my Chinese zodiac animal from the year before?</summary>

The animal changes at Chinese New Year, which falls between January 21 and February 20. If you were born earlier in the year than that, you belong to the previous animal: someone born on January 26, 1990 is a Snake, and the Year of the Horse began the next day. The dates for 1901 to 2100 come from the Hong Kong Observatory. For other years, a birthday from January 17 to February 22 shows both possible animals, such as "Rooster or Dog".

</details>

<details>
<summary>Which birth years does each generation cover?</summary>

The labels follow the Pew Research Center: Greatest Generation (everyone born before 1928), Silent Generation (1928–1945), Baby Boomer (1946–1964), Generation X (1965–1980), Millennial (1981–1996) and Generation Z (1997–2012). Everyone born from 2013 on is shown as Generation Alpha. Other sources draw these lines differently, and some start a Generation Beta around 2025.

</details>

<details>
<summary>Does it handle time zones?</summary>

Dates are compared as wall-clock values. If you paste a timestamp with an offset (`Z` or `+02:00`), only the date part is used.

</details>

<details>
<summary>Is my date of birth sent anywhere?</summary>

No. The calculation happens entirely in your browser; nothing is uploaded.

</details>
