## Example

A team meeting on 10 March 2027 from 14:00 to 15:00, time zone `America/New_York`, gives this Google Calendar link:

```
https://calendar.google.com/calendar/render?action=TEMPLATE&text=Team%20meeting&dates=20270310T190000Z/20270310T200000Z
```

14:00 in New York is 19:00 UTC on that day. Someone in London who opens the link sees 19:00, someone in Berlin 20:00. The Outlook.com, Microsoft 365 and Yahoo links hold the same moment.

## How to use the links

Put them in an email, on a web page or behind a button. Whoever clicks one signs in to their calendar, sees the event filled in and saves it. **Copy HTML** gives you one line with all four links, ready for a newsletter or website.

- **Outlook.com** is for personal Microsoft accounts (outlook.com, hotmail.com, live.com).
- **Microsoft 365** is for work and school accounts, also called Office 365.

## What you can enter

- **Title:** required. Line breaks become spaces.
- **Starts and ends:** from 1970 to 2099, at most 366 days apart. Without an end, a timed event lasts 60 minutes and a note says so.
- **Length in minutes:** 1 to 527040, instead of an end. If you give both, they must agree.
- **All day:** the end is the last day and is included, so 19 to 21 May is three days.
- **Time zone:** where the event takes place, such as `Europe/London`. Daylight saving time is applied for the date of the event. `UTC` and fixed offsets such as `UTC+2` work too. Abbreviations such as `EST` or `IST` are refused, because they have several meanings. Enter `floating` if everyone should get the same clock time in their own zone.
- **Description:** line breaks are kept. Simple HTML such as `<a href>` works in Google and Outlook; Yahoo removes the tags.

In a link you can also write `start=2027-03-10 2:00 PM` or `start=2027-03-10T19:00:00Z`. A UTC offset or `Z` fixes the moment, and the time zone is then only used to show it. Dates such as `03/04/2027` are refused, because they could be 3 April or 4 March. `2:30` is read as 02:30 in the morning, with a note.

## Limits

- A link can have at most 8000 characters. Above 2000 a note warns you, because some email programs cut long links. A space takes 3 characters in a link, an accented letter 6 and an emoji 12.
- Repeating events, guests and reminders are not supported.
- An all-day event of several days shows in Yahoo as running from midnight to midnight, because Yahoo links cannot mark it as all-day.
- When clocks go back, a time can happen twice. The first one is used, with a note. A time that is skipped when clocks go forward is refused.
- The calendar services do not document these links and can change them. Try each link once before you send it to many people.
- Time zone rules come from the IANA database, release 2026f. Changes that governments announce later are not included.

## FAQ

<details>
<summary>Why is there no Apple Calendar link?</summary>

Apple Calendar has no web page that a link could open with an event filled in. It needs an .ics file, which also works in Outlook and most other calendar apps. iPhone users with a Google, Outlook or Yahoo account can use the links above.

</details>

<details>
<summary>What time do people in other time zones see?</summary>

Their own local time. The links hold the exact moment in UTC, and each calendar converts it to the zone set in the account. Choose the time zone where the event takes place, not the zones of your guests.

</details>

<details>
<summary>Do the links change if I move the event?</summary>

No. All details are in the link itself. If the time changes, make new links and send them again. People who saved the old event have to change or delete it themselves.

</details>

<details>
<summary>Do people need an account?</summary>

Yes, with the service of the link they choose. If they are not signed in, the service asks them to do so first. You do not need an account to make the links.

</details>

<details>
<summary>Is my event sent to a server?</summary>

Not when you make the links: that happens in your browser. The details are part of the links, so everyone who gets a link can read them, and the calendar service receives them when a link is opened. Leave out passwords and private meeting codes if the link is public.

</details>
