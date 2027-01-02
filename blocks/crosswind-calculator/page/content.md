## How to use it

1. Enter the wind: the direction it comes from in degrees, then the speed, such as `300 at 20`.
2. Enter the runway, such as `27`. For several runways, put commas between them: `09/27, 18/36`.
3. Read the crosswind, the side it comes from, and the headwind or tailwind. With a gust, both are also given for the gust.

For several runways, the first line names the one with the most headwind. If none has a headwind, it names the one with the least tailwind.

## Formulas

- **Angle** = wind direction − runway heading
- **Crosswind** = wind speed × sin(angle). Positive is from the right, negative from the left.
- **Headwind** = wind speed × cos(angle). Negative is a tailwind.
- **Runway heading** = runway number × 10

**Worked example:** runway 27 with the wind from 300° at 20 kt. The runway heading is 270°, so the angle is 300° − 270° = 30°. The crosswind is 20 × sin 30° = 10.0 kt from the right, and the headwind is 20 × cos 30° = 17.3 kt.

| Angle | Crosswind, part of the wind speed | Headwind, part of the wind speed |
|---|---|---|
| 0° | 0% | 100% |
| 10° | 17% | 98% |
| 20° | 34% | 94% |
| 30° | 50% | 87% |
| 45° | 71% | 71% |
| 60° | 87% | 50% |
| 90° | 100% | 0% |

## What you can enter

| Wind | Meaning |
|---|---|
| `300 at 20` or `300/20` | From 300° at 20 kt |
| `300 at 20 gusting 30` or `300/20G30` | The same, with gusts of 30 kt |
| `300 at 10 m/s` | Another unit: kt, m/s, km/h or mph |
| `30020KT`, `30020G30KT`, `30010MPS` | The wind part of a METAR |
| `VRB05KT` | Variable direction at 5 kt |
| `00000KT` or `calm` | No wind |

- **Wind direction:** where the wind comes from, from 0 to 360 degrees. Before a slash it needs three digits, such as `090/15`. Letters such as `NW` are refused.
- **Speed:** without a unit it is read as knots, and a note says so. The form `30020KT` needs its unit. The result is in the unit that you enter. A gust is its full speed, above the steady speed.
- **Runway:** a number from 1 to 36, with L, R or C if it has one. `9` and `09` are the same. `09/27` gives both ends of one runway.
- **Exact heading:** use this field instead of the runway if you know the heading, such as `274.3`. On the command line, write `none` as the runway then.
- **Decimals:** at most two, with a point. A comma is refused in the wind and the heading.

## Limits

- Directions are used as entered, without a correction for magnetic variation. Runway numbers are magnetic. The wind in a METAR or TAF is true, and the wind from a tower or ATIS is magnetic.
- Runway numbers are rounded to 10°, so the real heading can be about 5° different. Use the exact heading for a closer result.
- The wind and the gust can be at most 100 kt, 51 m/s, 185 km/h or 115 mph. At most 20 runways (`09/27` counts as two) and 200 characters per field.
- Results are rounded to 0.1. Runways that are equal after rounding are named together.
- Not included: aircraft limits, whether to take off or land, takeoff distance, and reading a whole METAR.

## FAQ

<details>
<summary>Is the crosswind from the left or from the right?</summary>

It is the side as the pilot sees it when looking along the runway in the direction of its number. On runway 27 you look west. A wind from 300° then comes from the front right, and a wind from 240° from the front left.

</details>

<details>
<summary>What happens with a variable wind (VRB)?</summary>

It has no direction, so there is no angle to calculate with. The result gives the full speed as the worst case: that much crosswind from either side, or that much headwind or tailwind.

</details>

<details>
<summary>Do I have to convert the wind of a METAR?</summary>

A METAR gives the wind relative to true north, and runway numbers are relative to magnetic north. Where the magnetic variation is large, convert the direction before you enter it: subtract an easterly variation or add a westerly one. The wind from a tower or ATIS is already magnetic.

</details>

<details>
<summary>Should I use the steady wind or the gust?</summary>

Enter both, such as `300 at 20 gusting 30`, and you get the values for each. The gust is calculated with the same direction as the steady wind. Real gusts can also change direction.

</details>

<details>
<summary>Why does my runway 270 give an error?</summary>

Runway numbers leave out the last zero: a heading of 270° is runway 27. Enter `27` as the runway, or `270` in the field for the exact heading.

</details>
