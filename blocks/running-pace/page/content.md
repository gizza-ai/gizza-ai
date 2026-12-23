## Examples

| You want | Distance | Time | Pace | Result |
|---|---|---|---|---|
| Pace for a 4-hour marathon | `marathon` | `4:00:00` | | 5:41 per km, 9:09 per mile |
| Finish time of a half marathon | `half marathon` | | `12:00/mi` | 2:37:19 |
| Distance covered | | `45 min` | `5:00/km` | 9 km |
| min/km to min/mile | | | `5:00/km` | 8:03 per mile |
| Treadmill speed to pace | | | `10 mph` | 6:00 per mile, 3:44 per km |

Every result also shows the speed, the time for a 400 m lap, and the times for 1 km, 1 mile, 5K, 10K, half marathon and marathon at the same pace.

## Pace conversion

One mile is 1.609344 km. Multiply a pace per km by 1.609344 to get the pace per mile, and divide to go back. The speed in km/h is 60 divided by the pace in minutes per km.

| min/km | min/mile | km/h | mph |
|---|---|---|---|
| 4:00 | 6:26 | 15 | 9.32 |
| 4:30 | 7:15 | 13.33 | 8.28 |
| 5:00 | 8:03 | 12 | 7.46 |
| 5:30 | 8:51 | 10.91 | 6.78 |
| 6:00 | 9:39 | 10 | 6.21 |
| 7:00 | 11:16 | 8.57 | 5.33 |

## What you can enter

- **Distance:** a number with km, k, m, mi or yd, such as `10 km`, `5k` or `26 miles 385 yards`, or `marathon` (42.195 km) or `half marathon` (21.0975 km). Fractions such as `1/2 mile` are not accepted.
- **Time:** `1:45:00`, `25:30`, `1:40.91`, or with units, such as `1h 45min` or `9.58 s`.
- **Pace:** a time per distance, such as `5:00/km`, `8:03 min/mile` or `1:30/400m`, or a speed, such as `12 km/h`, `7.5 mph` or `3.5 m/s`. Ranges are not accepted.
- **Splits:** the elapsed time at an even pace. Automatic lists every 400 m below 3 km, otherwise every km, or every mile if you entered miles or yards. Above 100 splits it takes every 5, 10 or 50. The last split is the full distance and can be shorter.

If you fill in all three of pace, distance and time, they must agree to 0.2%. Otherwise the error shows the time that the pace would give.

### If something can be read in two ways

- **Two-part times:** `3:45` is 3 min 45 s, unless that is faster than 100 km/h. For a marathon it is therefore 3 h 45 min, and a note says so. Between 45 and 100 km/h you are asked. Without a distance, `3:45` is an error, and from `10:00` on it is minutes and seconds. Writing all three parts, `3:45:00`, is always clear.
- **Units:** a number without a unit is an error. m means metres and mi miles. `10M` and `8:00/m` could be either, so they are errors.
- **Commas:** `42,195 km` is 42.195 km and `1,500 m` is 1500 m, each with a note. `3,100 miles` could be 3.1 or 3100 miles and is an error.
- **Decimal minutes:** `5.5 min/km` is 5:30, with a note. `5.30 min/km` is an error, because it could be 5:30 or 5:18. The same goes for hours.

## Limits

- Distances from 50 m to 5000 km, times up to 2000 hours, speeds from 0.5 to 100 km/h, at most 500 splits, and 100 characters per field. A note tells you if the speed is above 45 km/h, faster than any runner.
- Paces are shown in whole seconds. Times are too, except that the time and splits have up to 2 decimals if they are under 10 minutes or you entered decimals. The calculation uses the exact values.
- Hills, heat and fatigue are not considered.

## FAQ

<details>
<summary>What pace do I need for a 4-hour marathon?</summary>

5:41 per km or 9:09 per mile, which passes halfway at 2:00:00. The exact pace is 341.27 seconds per km. If you run exactly 5:41 per km, you finish in 3:59:48.

</details>

<details>
<summary>Can I use my 5K pace to predict my marathon time?</summary>

No. The times for other distances assume that you keep exactly the same pace. Almost everyone runs a longer race more slowly, so your real marathon time will be later than the one shown.

</details>

<details>
<summary>Why does 26.2 miles give a different time than "marathon"?</summary>

A marathon is 42.195 km, which is about 26.219 miles. 26.2 miles is 42.165 km, so it is 30 metres short. The tool uses what you enter and adds a note. In the same way, 13.1 miles is a little shorter than a half marathon.

</details>

<details>
<summary>Why does my watch show a different pace?</summary>

GPS watches usually measure slightly more than the official distance, because you do not run the shortest line and the signal is not exact. The same time over a longer distance gives a faster pace on the watch.

</details>
