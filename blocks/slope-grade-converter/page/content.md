## Example

A wheelchair ramp with a slope of `1:12` and a rise of `30 in`:

- **Slope:** 8.33% = 4.76° = 1:12
- **Run:** 360 in (30 ft)
- **Slope length:** 361.248 in (30 ft 1.25 in), the surface you walk on

## Common slopes

| Slope | Percent | Degrees | Rise over 12 | Where you see it |
|---|---|---|---|---|
| 1:48 | 2.08% | 1.19° | 0.25/12 | Steepest cross slope of an ADA ramp; 1/4 in per ft |
| 1:20 | 5% | 2.86° | 0.6/12 | Steeper than this counts as a ramp under ADA |
| 1:12 | 8.33% | 4.76° | 1/12 | Steepest ramp in the ADA standards, with exceptions for existing sites |
| 1:10 | 10% | 5.71° | 1.2/12 | Steep road |
| 1:3 | 33.33% | 18.43° | 4/12 | Common roof; 3H:1V bank |
| 1:2 | 50% | 26.57° | 6/12 | 2H:1V bank |
| 1:1 | 100% | 45° | 12/12 | |

## How to write a slope

- **Percent:** `5%`
- **Degrees:** `5 deg`, `5°` or `4°45'49"`
- **Ratio:** `1:20`, `1 in 20` or `1 to 20`, with the rise first
- **Horizontal to vertical:** `2H:1V`, or `2:1` with "Horizontal to vertical" chosen
- **Roof pitch:** `4/12`
- **Length per length:** `1/4 in per ft`, `250 ft/mi`, `5 mm/m`
- **Per mille:** `50‰` or `50 per mille`

A minus sign at the start means downhill. The result always says how your input was read.

To calculate a slope, leave it empty and enter two of rise, run and slope length. With a slope and one length, you get the other two lengths. Lengths can be `8'6"`, `8 ft 6 in`, `10 1/2 in`, `2.5 m` and so on, in ft, in, yd, mi, mm, cm, m or km.

## Two orders for a ratio

For a ramp, `1:20` means 1 up for 20 along. In earthworks, `2:1` usually means 2 along for 1 up. Read the wrong way, that is 63° and not 27°.

This tool reads a ratio with a colon as rise to run unless you choose "Horizontal to vertical". If the result is steeper than 45°, a note shows the other reading. With letters, as in `2H:1V`, the order is clear. `1 in 20` always has the rise first, and `4/12` is refused if you chose "Horizontal to vertical".

## Rise over run or over slope length

Grade is normally the rise divided by the **horizontal** run (the tangent of the angle). Some people divide by the distance **along the slope** (the sine), because that is what an odometer or a tape on the ground measures. The two are close on roads and far apart on steep slopes:

| Angle | Rise ÷ run | Rise ÷ slope length |
|---|---|---|
| 5° | 8.75% | 8.72% |
| 10° | 17.63% | 17.36% |
| 30° | 57.74% | 50% |
| 45° | 100% | 70.71% |

The result shows both. If your percentage or ratio was measured along the slope, choose "Slope length, along the surface" in the last list. If you know the two lengths, enter them as rise and slope length.

## How it is calculated

- **Percent grade** = 100 × rise ÷ run = 100 × tan(angle)
- **Angle** = arctan(rise ÷ run)
- **n in 1:n** = run ÷ rise
- **Roof pitch** = 12 × rise ÷ run
- **Slope length** = √(rise² + run²)

## Limits

- A slope needs a unit. `5` is refused, because it could be 5%, 5° or 1:5.
- These are refused too, because they can mean two things: `1,500%`, `4-12`, `1 in 20 ft`, `1/4 pitch`, `5 grad`. `2,5%` is read as 2.5%, with a note.
- A slope can be from 0.0001% (1:1000000) to 1000000% (89.994°), or 0. 90° is vertical and has no grade.
- A length can be from 0.001 mm to 1000 km. Lengths without a unit (0.000001 to 1000000) are only accepted if none has one. Run and slope length must be above 0.
- `1,500 ft` is read as 1500, with a note. `1,500 m`, `1,500 mm` and `1.500 mm` are refused.
- If you enter more values than needed, they must agree to within 1%.
- A run and a slope length do not show the direction, so the slope is taken as going up.
- Each field can have up to 200 characters.
- This is arithmetic. It does not check building codes.

## FAQ

<details>
<summary>Is a 100% slope vertical?</summary>

No. 100% means the rise is as long as the run, which is 45°. Steeper slopes have more than 100%: 60° is 173%. A vertical wall has no grade, because its run is 0.

</details>

<details>
<summary>How do I convert percent grade to degrees?</summary>

Divide by 100 and take the arctangent. For 5%, arctan(0.05) = 2.86°. The other way, tan(2.86°) × 100 = 5%. You cannot just multiply: 50% is 26.57° and 100% is 45°.

</details>

<details>
<summary>How long must a ramp be?</summary>

Enter the slope and the rise. At 1:12, every inch of height needs 12 inches of run, so 30 in needs 30 ft. Landings are extra. Local rules may ask for a gentler slope, so check them.

</details>

<details>
<summary>What is a 4/12 roof in degrees?</summary>

18.43°, or 33.33%. The roof rises 4 inches for every 12 inches of horizontal run. The rafter is 1.0541 times the run, without the overhang.

</details>

<details>
<summary>Why is "1/4 pitch" refused?</summary>

It has two meanings. Written as a fraction, pitch is traditionally the rise divided by the whole width of the roof, so 1/4 pitch is 6/12. Many people use pitch for rise over run, which would make it 3/12. Write it as a rise over 12.

</details>

<details>
<summary>What does 1/4 inch per foot mean in percent?</summary>

2.08%, or 1:48. Enter it as `1/4 in per ft`. Without units, `1/4` is read as 1 up for 4 along, which is 25%.

</details>
