## Example

For 3 January 2026 in New York, without a time, the result starts with:

```
Full Moon, 99.8% illuminated

For: Saturday 2026-01-03, 12:00 UTC-05:00
Exact time of the Full Moon on this date: 05:03 UTC-05:00
```

It goes on with the Moon's age and distance, the next New Moon (Sunday 2026-01-18, 14:52) and Full Moon, and a list of the next phases.

## Why the time zone matters

A Full Moon is one moment for the whole Earth, but not one date. The Full Moon of 1 February 2026 is at 22:09 UTC. That is still 1 February in New York, and already 2 February in India:

| Time zone | Date and time of the same Full Moon |
|---|---|
| UTC | 1 February 2026, 22:09 |
| America/New_York | 1 February 2026, 17:09 |
| Asia/Kolkata | 2 February 2026, 03:39 |

The page starts with the time zone of your device. You can enter a place, such as `Europe/London`, or a UTC offset, such as `-05:00`. A place follows daylight-saving time; an offset stays the same all year. Every time in the result shows its offset. If you leave the time zone empty, UTC is used. Abbreviations such as EST or IST are not accepted, because they can mean more than one zone.

## The eight phases

| Phase | Lit part | Moon minus Sun |
|---|---|---|
| New Moon | almost 0% | 0° |
| Waxing Crescent | growing to 50% | |
| First Quarter | about 50% | 90° |
| Waxing Gibbous | growing from 50% | |
| Full Moon | almost 100% | 180° |
| Waning Gibbous | shrinking to 50% | |
| Last Quarter | about 50% | 270° |
| Waning Crescent | shrinking from 50% | |

New Moon, First Quarter, Full Moon and Last Quarter are exact moments: the direction of the Moon along the Sun's yearly path is then 0°, 90°, 180° or 270° ahead of the Sun. A date on which one of them falls is named after it for the whole day. All other dates get the name of the phase between two of them.

## How it is calculated

Many calculators count from a known New Moon in steps of 29.53 days, the average cycle. The real cycle is not regular, so that can be wrong by more than half a day. This page uses the methods of Jean Meeus's *Astronomical Algorithms*, which correct for the shape of the orbits and the pull of the Sun and the planets.

The times were compared with the tables of the US Naval Observatory for 1700, 1999, 2024, 2026 and 2100: all 249 phases agree to within a minute.

## What you can enter

- **Date:** 1 January 1600 to 31 December 2600, in the Gregorian calendar.
- **Time:** optional. Without a time, the illumination, age and distance are for 12:00 noon, and a phase earlier on the same day still counts as "next". With a time, the next phases are those after that time.
- **List:** 1 to 100 phases, or only New Moons, First Quarters, Full Moons or Last Quarters. For a whole year, enter 1 January and list 50. The list does not stop at the end of the year.

From the command line or in a link, the date can also be `now`, `today`, `tomorrow`, `yesterday`, `20260103`, `3 January 2026` or `Jan 3, 2026`, and a time can follow it: `2026-01-03 22:30`. A date such as `3/4/2026` is an error, because it could be in March or in April.

## Limits

- Times can differ by a minute from other sources. Close to midnight that can change the date; the result then has a note.
- From 2150 on, times can be off by several minutes or more, because nobody can predict exactly how fast the Earth will turn.
- The illumination is as seen from the center of the Earth. It is almost the same everywhere on Earth. The distance is also from the center, rounded to 100 km.
- Moonrise and moonset, eclipses, supermoons, names such as Harvest Moon, and zodiac signs are not included.

## FAQ

<details>
<summary>Why is a Full Moon not 100% illuminated?</summary>

The Moon usually passes a little above or below the point exactly opposite the Sun, so a thin edge stays dark: at least 99.8% is lit at the exact time. At noon on the date of the Full Moon, the value can be lower still, because the exact time can be up to half a day away.

</details>

<details>
<summary>How long is it from one Full Moon to the next?</summary>

29.53 days on average. A single cycle takes between about 29.3 and 29.8 days, because the orbits of the Moon and the Earth are not circles.

</details>

<details>
<summary>Can there be two Full Moons in one month?</summary>

Yes, about every two or three years. In UTC, May 2026 has one on the 1st and one on the 31st. The second is often called a blue moon. To find them, choose "Full Moons only" and list 13 or more.

</details>

<details>
<summary>Does the Moon have the same phase everywhere on Earth?</summary>

Yes. Only the clock time and the view differ. In the Southern Hemisphere the Moon looks upside down, so a waxing Moon is lit on the left instead of the right.

</details>

<details>
<summary>What does the age of the Moon mean?</summary>

The number of days since the last New Moon. A Full Moon is about 14 to 15.6 days old.

</details>
