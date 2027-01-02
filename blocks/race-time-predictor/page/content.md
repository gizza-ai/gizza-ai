## How to use it

1. Write the distance of a recent race with its unit: `5K`, `10 km`, `10 mi`, `half marathon`.
2. Write your finish time: `50:00`, `1:50:19` or `1h 50min`.
3. To see a distance that is not in the list, such as `30 km` or `20 mi`, add it as the other distance.

Use a race from the last weeks that you ran as fast as you could on a flat course. The closer its distance is to your goal, the better the prediction.

## What the result shows

- **Riegel:** the formula that most race predictors use.
- **Daniels:** the time with the same VDOT, a fitness score, by the equations of Daniels and Gilbert.
- **Likely range:** from the faster method to the slower one, widened by what real runners did.
- **Pace** per km and per mile for both methods.

## The two methods

**Riegel** (American Scientist, 1981): T2 = T1 × (D2 ÷ D1)^1.06. Each time the distance doubles, the time grows by a factor of 2.085. You can change the exponent: with a higher one you slow down more over longer distances.

**Daniels and Gilbert** (Oxygen Power, 1979) use two equations, with the speed v in metres per minute and the time t in minutes:

- oxygen cost = −4.60 + 0.182258 v + 0.000104 v²
- fraction of VO2max = 0.8 + 0.1894393 e^(−0.012778 t) + 0.2989558 e^(−0.1932605 t)

The VDOT is the first divided by the second. The predicted time for another distance is the time that gives the same VDOT.

## Worked example

You ran 10 km in 50:00 and want to run a half marathon.

1. Riegel: 50 min × (21.0975 ÷ 10)^1.06 = 110.3 min, which is 1:50:19.
2. Daniels and Gilbert: v = 200 m/min, so the oxygen cost is 36.01. The fraction at 50 minutes is 0.900. The VDOT is 36.01 ÷ 0.900 = 40.01, and a half marathon with this VDOT takes 1:50:52.
3. Likely range: 1:44:48 to 2:01:23.

## Where the range comes from

Vickers and Vertosick published the [race times of recreational runners](https://doi.org/10.1186/s13102-016-0052-y) in 2016. We compared both methods with the 5K, 10K, 10 mile, half marathon and marathon times of 2,164 of them, and chose the width so that about 8 of 10 results are inside. The range gets wider with the ratio of the two distances, and wider still for a marathon predicted from a shorter race. For other distances it is untested.

## Limits

- **Marathon from a 5K or 10K:** too optimistic for most runners. In the survey the typical marathon was 4 to 8% slower than the Riegel time from a shorter race. Look at the slower end of the range.
- Distances from 800 m to 100 km. Above the marathon both methods are rough.
- Riegel fitted his formula to times from about 3.5 to 230 minutes. The result says which distances are outside that.
- Times slower than 3 km/h, or faster than VDOT 90 (above all world records), are refused.
- The exponent can be from 1 to 1.25.
- One distance and one time, at most 60 characters in each field.
- Printed VDOT tables can differ by some seconds.
- Age, hills, heat and training are not considered.

## How unclear input is read

| You write | It is read as |
|---|---|
| `3:45` for a marathon | 3 h 45 min, because 3 min 45 s is not possible |
| `3:45` for a mile | 3 min 45 s |
| `45.30` | 45:30, with a note |
| `45.5` | An error: write `45:30` or `45.5 min` |
| `50` for 10 km | 50 minutes, with a note |
| `13.1` or `26.2 mi` | Half marathon or marathon, with a note |
| `10` as a distance | An error: write `10 km` or `10 mi` |
| `10M` | An error: miles or metres? |

## FAQ

<details>
<summary>Which of the two methods should I trust?</summary>

For most distances they differ by less than the day-to-day changes of a runner. In the survey neither was clearly better. If they differ, use the range.

</details>

<details>
<summary>Why is my marathon slower than predicted?</summary>

Both methods assume that you have trained for the distance. Many runners have the speed for the predicted time but not the endurance for the last 10 km. A half marathon predicts a marathon better than a 5K does.

</details>

<details>
<summary>How do I find my own Riegel exponent?</summary>

Take two recent races at different distances. The exponent is ln(T2 ÷ T1) ÷ ln(D2 ÷ D1). With 5K in 24:00 and 10K in 50:30 it is ln(2.104) ÷ ln(2) = 1.07. Two races are little data, so do not trust a value far from 1.06.

</details>

<details>
<summary>What is a good VDOT?</summary>

It is a score to compare your own races. A 5K in 30:00 gives about 31, a 5K in 20:00 about 50, and the world records from 800 m to the marathon are between 83 and 88. It is often close to the VO2max from a laboratory, but not the same.

</details>

<details>
<summary>Can I predict a shorter race from a marathon?</summary>

Yes. In the survey most runners were faster over the shorter distance than predicted from their marathon, and the range allows for that.

</details>
