## Example

For latitude 51.5074, longitude -0.1278 (London) on 21 June 2026, in the time zone `Europe/London`:

```
Sunrise: 04:43, in the NE (49°)
Sunset: 21:22, in the NW (311°)
Day length: 16 h 39 min
Solar noon: 13:02, the Sun is 61.9° above the horizon

Date: Sunday 2026-06-21
Place: 51.5074° N, 0.1278° W
Times are in Europe/London (UTC+01:00)

Civil twilight:        starts 03:55, ends 22:09
Nautical twilight:     starts 02:41, ends 23:24
Astronomical twilight: all night (the Sun never gets 18° below the horizon)
```

## Coordinates and time zone

Place names are not looked up. Copy the coordinates from a map: if you paste a pair such as `51.5074, -0.1278`, both fields are filled in. Or let your browser enter where you are. North and east are positive, south and west negative. `33.8688 S` and `51°30'27"N` also work. `51.30` is decimal degrees, not 51°30'.

The page starts with the time zone of your device. For a place elsewhere, choose its own time zone, or the times are those of your clock, not of the clocks there. A zone such as `America/New_York` follows daylight-saving time; an offset such as `-05:00` stays the same all year. If you leave the field empty, UTC is used. Abbreviations such as EST or IST are not accepted, because they can mean more than one zone.

## What the times mean

| | Center of the Sun | Roughly |
|---|---|---|
| Sunrise and sunset | 0.833° below the horizon | The upper edge of the Sun touches the horizon |
| Civil twilight | down to 6° below | Light enough to do most things outside |
| Nautical twilight | down to 12° below | The horizon at sea can still be seen |
| Astronomical twilight | down to 18° below | After it, the sky is fully dark |

The 0.833° is half the width of the Sun, plus 0.57° by which air normally bends its light. Directions are in degrees from true north: 90° is east, 270° is west.

## Midnight sun and polar night

Near the poles there are days without a sunrise or sunset. The result then says that the Sun is up all day (24 hours of daylight) or below the horizon all day (0 hours), and still gives the twilights that do happen. On a day in between, the Sun can rise without setting, or set without rising.

A day here is the 24 hours around solar noon. In a far northern summer the Sun can set after midnight, so a time can be on the next date. The result then shows that date.

## How exact it is

The Sun's position is calculated with the equations from Jean Meeus's *Astronomical Algorithms*, on which the NOAA Solar Calculator is also based. The times agree to within a minute with the 2026 tables of the US Naval Observatory for New York and, except on a few days, Tromsø. Those days are at the start and end of the midnight sun, or of the nights without full darkness. The Sun then moves almost along the horizon or the twilight limit, and a tiny difference changes the time by minutes.

- Real sunrise depends on the weather, because cold or dense air bends light more. Close to polar day or night that can be many minutes; the result then has a note.
- The horizon is flat and at sea level. Mountains, buildings and your own height are not included.
- Dates go from 1 January 1600 to 31 December 2600, in the Gregorian calendar.
- You can list 1 to 366 days. The list has sunrise, sunset and day length; twilight is for the first date.
- Each text field takes up to 100 characters.
- Moonrise and golden hour are not included.

On the command line, write negative numbers with their name, as in `longitude=-0.1278`. There or in a link, the date can also be `today`, `tomorrow`, `yesterday`, `20260621`, `21 June 2026` or `Jun 21, 2026`. A date such as `3/4/2026` is an error, because it could be in March or in April.

## FAQ

<details>
<summary>Why is the day longer than 12 hours at the equinox?</summary>

Day length counts from the first to the last edge of the Sun, and air lifts the Sun by about its own width. At the equator every day lasts about 12 hours and 7 minutes.

</details>

<details>
<summary>Why is the earliest sunset not on the shortest day?</summary>

Because solar noon shifts a little every day. In December it gets later by about half a minute a day. So in New York the earliest sunset is around 7 December, two weeks before the shortest day.

</details>

<details>
<summary>Why does another site give a time that is a minute different?</summary>

Times are rounded to the minute, and sites use slightly different coordinates for the same city. 20 km to the east or west is already about a minute at the latitude of London.

</details>

<details>
<summary>When does it get completely dark?</summary>

At the end of astronomical twilight. North of about 48.5°, that does not happen for some time around 21 June: the Sun then never gets 18° below the horizon.

</details>

<details>
<summary>Is my location sent anywhere?</summary>

The calculation runs on your device and does not send your coordinates. If you use "Use my location", your browser finds the position, and it may use its own location service for that.

</details>
