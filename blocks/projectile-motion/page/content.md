## Examples

| You enter | Result |
|---|---|
| 20 m/s at 45° | range 40.7886 m, maximum height 10.1972 m, flight time 2.88419 s |
| 20 m/s at 45°, gravity 9.8 | range 40.8163 m, maximum height 10.2041 m, flight time 2.88615 s |
| 15 m/s at 0°, launch height 100 m | lands 67.7401 m away after 4.51601 s, at 46.7582 m/s |
| 20 m/s at 45°, gravity `moon` | range 246.914 m, flight time 17.4594 s |
| speed `solve`, 30°, distance 90 m, gravity 9.8 | 31.9131 m/s |
| 9 m/s, angle `solve`, launch height 2.1 m, target 4.6 m away and 3.05 m high | 30.0286° or 71.6401° |

You also get the speed and angle of the impact, the velocity components, the equation of the path, and the angle that gives the longest range. The plot can be downloaded as an SVG picture.

## Three things you can do

- **Calculate a flight:** enter the speed and the angle.
- **Find the speed or the angle for a target:** write `solve` in that field, or leave it empty, and enter the distance. The landing height is the height of the target. Two angles usually work: a low, fast path and a high, slow one.
- **Check the height at a distance:** enter the speed, the angle and a distance, for example to see if a ball clears a wall. A ball at 25 m/s and 40° from a height of 1.5 m is 10.0322 m high at a distance of 50 m.

## Formulas

With launch speed *v*, angle *θ*, launch height *h* above the landing point, and gravity *g*:

- Velocity components: v<sub>x</sub> = v cos θ and v<sub>y</sub> = v sin θ
- Flight time: t = (v<sub>y</sub> + √(v<sub>y</sub>² + 2gh)) / g
- Range: R = v<sub>x</sub> t
- Maximum height above the launch: v<sub>y</sub>² / (2g), if the launch is upward
- Path: y = h + x tan θ − g x² / (2v<sub>x</sub>²)
- Angle for the longest range: tan θ = v / √(v² + 2gh)

If the launch and the landing are at the same height, h is 0. The range is then v² sin(2θ) / g, and 45° goes farthest.

**Worked example:** 20 m/s at 45° from a height of 1.5 m. Both velocity components are 14.1421 m/s. The flight time is (14.1421 + √(200 + 2 × 9.80665 × 1.5)) / 9.80665 = 2.98662 s, so the range is 14.1421 × 2.98662 = 42.2372 m.

| Angle, at 20 m/s from the ground | Range | Maximum height | Flight time |
|---|---|---|---|
| 15° | 20.3943 m | 1.36616 m | 1.05569 s |
| 30° | 35.324 m | 5.09858 m | 2.03943 s |
| 45° | 40.7886 m | 10.1972 m | 2.88419 s |
| 60° | 35.324 m | 15.2957 m | 3.5324 s |
| 75° | 20.3943 m | 19.0282 m | 3.93988 s |

## What you can enter

- **Speed:** a number, or a number with `m/s`, `km/h`, `mph`, `ft/s`, `knots`, `km/s` or `cm/s`.
- **Angle:** degrees from −90 to 90 above the horizontal. Negative angles aim downward. For radians, write `0.785 rad` or `pi/4`.
- **Heights and distance:** a number, or a number with `m`, `cm`, `mm`, `km`, `ft`, `in`, `yd` or `mi`, or `5 ft 6 in`.
- **Gravity:** a number in m/s², or a number with `m/s2`, `ft/s2` or `g`, or a name from the table below.
- **Table:** 2 to 500 points of the path with time, position and velocity, separated by commas for a spreadsheet.

| Name | Gravity |
|---|---|
| `earth` | 9.80665 m/s² (standard gravity) |
| `moon` | 1.62 m/s² |
| `mars` | 3.71 m/s² |
| `mercury` | 3.7 m/s² |
| `venus` | 8.87 m/s² |
| `jupiter` | 24.79 m/s² |
| `saturn` | 10.44 m/s² |
| `uranus` | 8.87 m/s² |
| `neptune` | 11.15 m/s² |
| `pluto` | 0.62 m/s² |

### If something can be read in two ways

- **Commas:** `1,500` could be 1500 or 1.5, so it is an error. `12,5` is read as 12.5, with a note.
- **Negative launch height:** `-20` could mean a cliff of 20 m or a launch 20 m below the target. The message says what to enter for each.
- **Gravity without a unit:** `32.2` is an error with metric units, because it is Earth's gravity in ft/s². So is `9.81` with imperial units.
- **Small angles:** `0.785` is read as degrees, with a note about radians.
- **Imperial speed:** `60` is feet per second, with a note. For miles per hour, write `60 mph`.
- **Raised landing point:** the projectile passes that height twice. The result is for the way down. A speed or angle found with `solve` can also hit the target on the way up, and the result says so.

## Limits

- Air resistance, wind and spin are ignored. Real balls, bullets and arrows fly differently, and light or fast objects very differently.
- The ground is flat and gravity is constant. Above about 50 km of range or height, the result has a note about this.
- Speeds up to 100,000 m/s, heights and distances up to 10,000 km, gravity from 0.01 to 1000 m/s², and at most 60 characters per field.
- Results have 6 significant digits.

## FAQ

<details>
<summary>Why is my textbook answer slightly different?</summary>

Usually because of gravity. The default here is standard gravity, 9.80665 m/s². Many books use 9.8, 9.81 or 10. Enter the number your book uses. Books also often round in the middle of a calculation.

</details>

<details>
<summary>Is 45° always the best angle?</summary>

Only if the projectile lands at the height it started from. From a higher launch point the best angle is lower: at 15 m/s from a 100 m cliff it is 17.8°. To a higher landing point it is above 45°. The result shows the best angle for your speed and heights.

</details>

<details>
<summary>How do I calculate an object thrown horizontally?</summary>

Enter 0 as the angle and the height above the ground as the launch height. The flight time then depends only on the height, not on the speed.

</details>

<details>
<summary>Is the maximum height measured from the ground or from the launch?</summary>

From the level where height is 0, normally the ground. If the launch is not at height 0, the result also shows the height above the launch point.

</details>

<details>
<summary>Why are there two angles for one target?</summary>

A flat path and a steep path can end at the same point. Without a difference in height, the two angles add up to 90°. At the lowest speed that reaches the target, they become one angle.

</details>

<details>
<summary>Does the mass matter?</summary>

No. Without air resistance, all objects fall equally fast. With air resistance, a heavy ball goes farther than a light one of the same size.

</details>
