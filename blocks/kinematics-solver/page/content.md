## How to use it

1. Choose which direction is positive, such as forwards or up. Use it for all values.
2. Fill in the three values that you know. Leave the other two empty.
3. Read the two answers, and the equations with your numbers filled in.

**Signs matter.** Braking is an acceleration with the opposite sign of the velocity, so for a car that moves forwards it is negative. For a ball that you throw up, gravity is `-9.81 m/s²` if up is positive.

## The equations

| Equation | Without |
|---|---|
| v = u + at | s |
| s = ut + ½at² | v |
| v² = u² + 2as | t |
| s = ½(u + v)t | a |
| s = vt − ½at² | u |

Here s is the displacement, u the initial velocity, v the final velocity, a the acceleration and t the time.

**Worked example:** a car at 20 m/s brakes with −5 m/s² until it stops. So u = 20, v = 0 and a = −5.

- v = u + at gives t = (0 − 20) ÷ (−5) = 4 s.
- v² = u² + 2as gives s = (0² − 20²) ÷ (2 × (−5)) = 40 m.

## What you can enter

| Value | Units | Examples |
|---|---|---|
| Displacement | m, km, cm, mm, ft, mi, yd, in | `75 m`, `-30` |
| Velocity | m/s, km/h (or kph), mph, ft/s, km/s, cm/s, kn | `20 m/s`, `100 km/h`, `0` |
| Acceleration | m/s², ft/s², g, cm/s², km/h/s, mph/s | `2 m/s²`, `2 m/s^2`, `-9.81`, `-g` |
| Time | s, min, h, ms | `8 s`, `1.5 min` |

- **No unit:** the number is read in m, m/s, m/s² or s, and a note says so. If one velocity is in another unit, such as km/h, the other one needs a unit too, unless it is 0. The accelerations 32, 32.17, 32.174 and 32.2 also need one, because they look like gravity in ft/s².
- **Gravity:** `g` is standard gravity, 9.80665 m/s². Schoolbooks use 9.8 or 9.81, so type that number to get their answer. `9.81 g` is refused: write `9.81 m/s²` or `1 g`.
- **Numbers:** use a point for decimals, and no commas, spaces or other separators. `1,500` and `4,5` are refused: write `1500` and `4.5`.
- **Feet and inches:** write `5 ft` or `6 in`. The marks in `5'` and `6"` are refused.
- **Unknown values:** leave them empty. On the command line, write `none`.

## Limits

- Only motion in a line with constant acceleration. Not included: motion in two dimensions, changing acceleration, air resistance, forces, and two objects that meet.
- Exactly three values. With four or five you get an error, because the tool does not choose which ones to use.
- Each value is 0, or has a size from 1e-20 to 1e20 in SI units. The time cannot be negative. At most 100 characters per field, and no sums, ranges or compound values such as `5 ft 6 in` or `1:30`.
- Results are in SI units, with your own units next to them. They are calculated from exact fractions and then rounded to 6 significant digits, and whole numbers are shown in full.
- The equations leave out relativity. A note appears above 10% of the speed of light.

## FAQ

<details>
<summary>Why are there sometimes two answers?</summary>

If you enter the displacement, the acceleration and one velocity, the time comes from a quadratic equation. A ball thrown up at 15 m/s is at a height of 10 m twice: after 0.982 s on the way up, and after 2.076 s on the way down. Both answers are shown. A negative time is before the start, so it is left out with a note.

</details>

<details>
<summary>What does "never gets to" mean?</summary>

The equation v² = u² + 2as has no solution, because v² would be negative. A ball thrown up at 15 m/s only gets to about 11.47 m, so it is never at 20 m. The error says where the object stops. If it should get there, check the signs.

</details>

<details>
<summary>What is the difference between displacement and distance?</summary>

Displacement is how far the object ends from where it starts, with a sign. Distance is the length of the path. They are different if the object turns back: a ball that you catch where you threw it has a displacement of 0. The result then also gives the distance travelled.

</details>

<details>
<summary>How do I solve a free fall problem?</summary>

For something that you drop, take down as positive: the initial velocity is `0` and the acceleration is `9.81`. Then add the height as the displacement, or the time. For something that you throw up, take up as positive and use `-9.81`.

</details>

<details>
<summary>Why do I get an error about a negative time?</summary>

The signs do not fit together. An object that goes from 20 m/s to 0 cannot have an acceleration of +5 m/s². Enter `-5`.

</details>
