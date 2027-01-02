## Examples

| You want | What to enter | Result |
|---|---|---|
| Pace for a swim | distance `400 m`, time `6:40` | 1:40 per 100 m, 1:31.4 per 100 yd |
| Finish time | distance `1650 yd`, pace `1:30/100yd` | 24:45 |
| Distance covered | time `30:00`, pace `1:40/100m` | 1800 m |
| Yard pace to metre pace | pace `1:30/100yd` | 1:38.4 per 100 m |
| Critical swim speed | 400 time `6:40`, 200 time `3:10` | 1:45 per 100 m |

Every result also shows the speed, the time per length if you choose a pool, and the times for common distances at the same pace.

## Critical swim speed (CSS)

Critical swim speed is an estimate of the fastest pace you can hold for a long swim. You need two all-out swims, a 400 and a 200, with a full recovery between them.

- CSS pace per 100 = (400 time − 200 time) ÷ 2
- CSS = 200 ÷ (400 time − 200 time), in metres per second if you swam metres

With 6:40 and 3:10, that is (400 − 190) ÷ 2 = 105 seconds, or 1:45 per 100. If you also enter a distance or a time but no pace, the tool uses the CSS pace.

The 400 must take more than twice as long as the 200. If it does not, you held your 200 pace for the whole 400, so the trials do not fit and the result has a warning. A 400 time at or below the 200 time is an error. There is also a note if the 400 took more than 2.5 times as long.

Choose the 25 yd pool if you swam 400 and 200 yards. Otherwise the trials are read as metres.

## Yards and metres

One yard is exactly 0.9144 m, so a pace per 100 yd is the pace per 100 m times 0.9144.

| Per 100 yd | Per 100 m |
|---|---|
| 1:00 | 1:05.6 |
| 1:15 | 1:22 |
| 1:30 | 1:38.4 |
| 1:45 | 1:54.8 |
| 2:00 | 2:11.2 |

This converts the distance only. A shorter pool has more turns, and most swimmers are faster with more turns, so your real time in another pool will differ. The tool does not correct for this.

## What you can enter

- **Pace:** a time per distance, such as `1:40/100m`, `1:30 per 100 yd` or, with a pool, `0:25/length`, or a speed, such as `1.2 m/s`, `3.5 km/h` or `2 mph`. Ranges are not accepted.
- **Distance:** one swim in m, yd, km or mi, or `64 lengths` if you choose a pool. Sets such as `10 x 100 m` are not accepted.
- **Time:** `6:40`, `1:05.3`, `1:05:00`, or with units, such as `58.5 s` or `25 min`.
- **Splits:** the elapsed time at an even pace. Automatic lists every length up to 200 m or yd (every 50 without a pool), then every 100, or every 500, 1000 or 5000 for long swims. The last split is the full distance and can be shorter.

If you fill in all three of pace, distance and time, they must agree to 1%. Otherwise the error shows the time that the pace would give.

### If something can be read in two ways

- **Two-part times:** `1:05` is 1 min 5 s, unless that is faster than 4 m/s and 1 h 5 min is possible. For 3.8 km it is therefore 1 h 5 min, and a note says so. Without a distance, two-part times below `10:00` are an error. Write `0:01:05` or `1:05:00`.
- **Points instead of colons:** `1.05` and `1.05 min` are errors, because 1.05 minutes is 1:03, not 1:05. `1.05.32` is also an error.
- **Units:** a distance or pace without a unit uses the unit of the pool, and a pace can also use the unit of the distance. A note says so. If neither is known, or they differ, it is an error. `400M` is read as metres, but below 50 a capital M is an error, because it could be miles.
- **Miles and laps:** `mile` is an error, because it could be 1650 yd, 1500 m or 1760 yd. `1 mi` is the full mile. `laps` is an error, because a lap can be one length or two.
- **Commas:** `1,500 m` is 1500 m, with a note.

## Limits

- Distances from 10 m to 200 km, times up to 240 hours, speeds from 0.1 to 4 m/s, at most 500 splits, and 100 characters per field. A note tells you if the speed is above 2.65 m/s, faster than the best sprinters.
- Paces are shown to a tenth of a second. Times are too, but in whole seconds from 1 hour, or in hundredths if you entered decimals. The calculation uses the exact values.
- If a distance is not a whole number of lengths, such as 1500 m in a 25 yd pool, a note shows the nearest whole lengths.
- The times for other distances assume an even pace. They are not race predictions.

## FAQ

<details>
<summary>How far is a mile in a pool?</summary>

It depends on the pool. In a 25 yd pool the mile is 1650 yd (66 lengths). In a metre pool the metric mile is 1500 m (60 lengths of 25 m or 30 of 50 m). A full mile is 1760 yd or 1609.344 m, longer than both.

</details>

<details>
<summary>Is this the critical swim speed test by Ginn?</summary>

Not exactly. Coaching sources describe Ginn's 1993 version with a 400 m and a 50 m swim: 350 ÷ (400 time − 50 time). This tool uses the common coaching version with a 400 and a 200. The two give different numbers, so use the same test each time you compare.

</details>

<details>
<summary>Can I use times from a 50 and a 400?</summary>

No, the formula here is only for a 400 and a 200. If you enter a 50 or 100 time as the 200, the result is far too slow, and a note tells you that the 400 is more than 2.5 times as long.

</details>

<details>
<summary>Why are my first and last lengths different from the splits?</summary>

The splits assume exactly the same speed all the way. In a real swim the first length is faster because of the dive or push, and most people slow down and speed up during a swim.

</details>
