## Examples

| Test | Result | VO2 max |
|---|---|---|
| Cooper 12-minute run | 2400 m | 42.4 |
| Cooper 12-minute run | 1.5 miles | 42.7 |
| 1.5-mile run | 13:00 | 40.7 |
| 1.5-mile run | 10:30 | 49.5 |
| Rockport walk, woman, 30 years, 155.5 lb | 13:34, heart rate 145 | 42.3 |

**Worked example:** a man of 45 runs 2400 m in 12 minutes. The Cooper formula gives (2400 − 504.9) ÷ 44.73 = 42.4 ml/kg/min. Among men aged 40 to 49 that is between the 70th and 80th percentile. With the typical error of about 5, his real value is probably somewhere from 37.4 to 47.4, which is from the 50th to the 90th percentile.

## How to do the tests

- **Cooper test:** run as far as you can in exactly 12 minutes on a flat track. Walking is allowed. Enter the distance.
- **1.5-mile run:** run 1.5 miles (2414 m, six laps of a 400 m track and 14 m) as fast as you can. Enter the time.
- **Rockport walk:** walk one mile (1609 m, four laps of a 400 m track and 9 m) as fast as you can, without jogging. Take your heart rate right at the end: with a monitor, or count the beats for 15 seconds and multiply by 4. Enter the time, the heart rate, your weight, age and sex.

The two runs are all-out efforts. If you have a heart or lung condition, have symptoms during exercise or are not used to hard exercise, ask a doctor first.

## Formulas and their usual error

| Test | Formula | Source |
|---|---|---|
| Cooper | (meters − 504.9) ÷ 44.73 | [Cooper 1968](https://pubmed.ncbi.nlm.nih.gov/5694044/) |
| 1.5-mile run | 3.5 + 483 ÷ minutes | ACSM's Guidelines for Exercise Testing and Prescription |
| Rockport | 132.853 − 0.0769 × lb − 0.3877 × age + 6.315 (men only) − 3.2649 × minutes − 0.1565 × heart rate | [Kline et al. 1987](https://pubmed.ncbi.nlm.nih.gov/3600239/) |

All three are typically wrong by about 5 ml/kg/min. About two of three people are within that, the others are further off.

- **Cooper:** in [104 adults](https://pmc.ncbi.nlm.nih.gov/articles/PMC11988673/) the difference to a treadmill test was 2.4 on average with a standard deviation of 5.1. In [73 college athletes](https://pmc.ncbi.nlm.nih.gov/articles/PMC13405666/) the formula was 6.0 too low on average. Cooper's own study had only men, aged 17 to 52.
- **1.5-mile run:** the standard error was 5.3 in [114 people](https://digitalcommons.wku.edu/ijesab/vol2/iss11/8) and 4.1 in [38 women](https://pubmed.ncbi.nlm.nih.gov/2028096/). The formula is the usual energy cost of running at your average speed, so it is too high if you walk much of the way. A note appears above 18 minutes.
- **Rockport:** the standard error was 4.6 in the same 38 women. The formula was made with people aged 30 to 69. In [college students](https://pubmed.ncbi.nlm.nih.gov/8047707/) it gave 16 to 23% too much.

## Percentile

The percentile says how many people of your age group and sex have a lower value. It comes from one table: [Kaminsky et al. 2022](https://pubmed.ncbi.nlm.nih.gov/34809986/), treadmill tests with measured oxygen use of apparently healthy US adults aged 20 to 89 (the FRIEND registry). There is no percentile for other ages.

These are the values of the table in ml/kg/min. The tool also uses the steps between them, from the 10th to the 90th.

| Age | Men 10th | Men 50th | Men 90th | Women 10th | Women 50th | Women 90th |
|---|---|---|---|---|---|---|
| 20 to 29 | 28.6 | 46.5 | 58.6 | 22.5 | 36.6 | 49.0 |
| 30 to 39 | 24.9 | 39.7 | 55.5 | 18.6 | 28.3 | 42.1 |
| 40 to 49 | 22.1 | 35.3 | 50.8 | 17.2 | 25.7 | 37.8 |
| 50 to 59 | 18.6 | 29.2 | 43.4 | 16.5 | 22.9 | 32.4 |
| 60 to 69 | 15.8 | 24.6 | 37.1 | 13.4 | 19.6 | 27.3 |
| 70 to 79 | 13.6 | 20.6 | 29.4 | 12.3 | 17.2 | 22.8 |
| 80 to 89 | 12.9 | 17.6 | 22.8 | 11.4 | 15.4 | 20.8 |

The table has no names such as "good" or "poor", so the tool gives none.

## What you can enter

| Field | Smallest | Largest | Write it like |
|---|---|---|---|
| Distance (Cooper) | 1000 m | 4800 m | `2400 m`, `2.4 km`, `1.5 miles`, `2600 yards` |
| Time, 1.5 miles | 6:00 | 30:00 | `12:30`, `12 min 30 s`, `750 s` |
| Time, Rockport | 8:00 | 30:00 | `15:20` |
| Heart rate | 60 | 220 | `140` |
| Weight | 30 kg (66.1 lb) | 250 kg (551.2 lb) | `70 kg`, `155 lb` |
| Age | 10 | 100 | `45` |

- **Times with a point:** `12.30` is refused, because it could be 12:30 or 12.3 minutes, which is 12:18. `1230` is refused too. `12.5` is read as 12:30, with a note.
- **Distances without a unit:** 2400 is read as meters, with a note. 1.5 is refused, because it could be km or miles.
- **Weight without a unit** is refused. Stone is not supported.
- **Commas:** `2,400 m` is read as 2400 m and `2,4 km` as 2.4 km, with a note.
- **Rockport results** below 10 or above 75 are refused, because the formula does not work there.
- Each field takes at most 100 characters.

## FAQ

<details>
<summary>What is VO2 max?</summary>

It is the largest amount of oxygen your body can use during hard exercise, in milliliters per kilogram of body weight per minute (ml/kg/min). A higher value means better endurance. Only a lab test with a breathing mask measures it.

</details>

<details>
<summary>Which test should I choose?</summary>

If you run regularly, take the Cooper test or the 1.5-mile run. If you do not run and are 30 to 69 years old, take the Rockport walk. To follow your progress, repeat the same test under the same conditions, because two different tests can easily differ by several points.

</details>

<details>
<summary>Which heart rate does the Rockport test need?</summary>

The heart rate right at the end of the walk, not the resting heart rate and not the average. With a resting heart rate the result is far too high. Medicine that slows the heart, such as beta blockers, also makes the result too high.

</details>

<details>
<summary>Can I use a 5 km or 10 km race time?</summary>

No. Each formula works only for its own test. A time for another distance is not converted.

</details>

<details>
<summary>Why does another calculator show a different percentile or rating?</summary>

It probably uses another table. Most values in the 2015 table of the same registry are higher than those of 2022, and the tables of the Cooper Institute come from estimates of treadmill time instead of measured oxygen use.

</details>

<details>
<summary>Why is my watch showing another value?</summary>

A watch estimates VO2 max from your heart rate and pace, with its own error. Neither number is a measurement, so a difference of a few points means little.

</details>
