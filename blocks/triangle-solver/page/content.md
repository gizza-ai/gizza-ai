## How to use it

1. Write the three parts you know, each with its name: `a=5, b=7, C=60°`.
2. Small letters are sides and capital letters are angles. Side `a` is opposite angle `A`, `b` opposite `B`, and `c` opposite `C`, so angle `C` is between sides `a` and `b`.
3. For a right triangle, tick the box and enter two parts. `C` is then 90° and `c` is the hypotenuse. Two numbers without names are read as the two legs.

At least one part must be a side. The first line of the result shows how your input was read.

## What you can enter

| Known | Name | Example |
|---|---|---|
| Three sides | SSS | `a=13, b=14, c=15` or only `13, 14, 15` |
| Two sides and the angle between them | SAS | `a=5, b=7, C=60°` |
| Two angles and the side between them | ASA | `A=40°, B=60°, c=8` |
| Two angles and another side | AAS | `A=40°, B=60°, a=5` |
| Two sides and an angle opposite one of them | SSA | `A=30°, a=6, b=10` |

- **Angles:** `60`, `60°`, `60 deg`, `60°30'`, `1.05 rad` or `pi/3`. Pi is always radians.
- **Sides:** `7.25`, `2/3`, `sqrt(3)/2` or `5 cm`. Units are nm, µm, mm, cm, dm, m, km, in, ft, yd and mi, with the same unit for all sides.
- **Other names:** `alpha`, `beta`, `gamma`, and `AB`, `BC`, `CA` for the side between two corners.

## Worked example: two sides and the angle between them

Take a = 5, b = 7 and C = 60°.

1. Law of cosines: c = √(5² + 7² − 2 × 5 × 7 × cos 60°) = √39 = 6.245.
2. Law of cosines again: cos A = (7² + 6.245² − 5²) ÷ (2 × 7 × 6.245) = 0.7206, so A = 43.8979°.
3. B = 180° − 43.8979° − 60° = 76.1021°.
4. Area = ½ × 5 × 7 × sin 60° = 15.1554.

## When two triangles fit

With two sides and an angle opposite one of them (SSA), there can be two triangles, one or none. Take A = 30° and b = 10. The height from corner C is b × sin A = 5, and side a must reach that far:

| Side a | Triangles |
|---|---|
| 4 | None: a is shorter than the height |
| 5 | One, with B = 90° |
| 6 | Two: B = 56.4427° with c = 11.9769, and B = 123.5573° with c = 5.3436 |
| 10 or more | One |

The tool always shows both triangles if there are two. If A is 90° or more, there is one triangle when a is longer than b, and otherwise none.

## Limits

- Sides from 1e-9 to 1e12 and angles from 0.0001° to 179.9999°. The third angle must also have at least 0.0001° left.
- Exactly three parts, because more can contradict each other. The exception is three angles that add up to 180° with one side.
- One triangle at a time, with at most 500 characters.
- Results have 0 to 10 decimals. Values below 1 get one more digit than that, counted from the first digit that is not zero, and no value has more than 12 digits.
- No triangles on a sphere, no triangles from coordinates, and no area, perimeter or height as a known part.

## FAQ

<details>
<summary>Why can't I solve a triangle from three angles?</summary>

Three angles give the shape but not the size. A triangle with angles of 60°, 60° and 60° can have sides of 1 cm or 1 km. Add one side and leave out one of the angles.

</details>

<details>
<summary>What does "these sides do not close" mean?</summary>

The two shorter sides together must be longer than the longest side. With sides 1, 2 and 5, the short ones cannot reach each other. If 1 + 2 = 3 is exactly the longest side, everything lies on one line and there is no triangle either.

</details>

<details>
<summary>My triangle has a right angle. Why do I get two solutions close to 90°?</summary>

Your numbers are probably rounded. With a = 4, b = 5 and A = 53.13°, the height is 3.99999, slightly less than 4, so two thin variants fit, with B = 89.9° and B = 90.1°. Enter the right angle itself, such as `B=90°`, and leave out a rounded value.

</details>

<details>
<summary>How are 1,500 and 5,5 read?</summary>

`a=1,500` is 1500, with a note, and `a=5,5` is 5.5. For an angle, `60,125` is 60.125, because an angle of a triangle is less than 180°. Between three numbers without names, put a space or a semicolon if they have decimal commas: `3,5; 4,5; 5,5`.

</details>

<details>
<summary>What do the two circle radii mean?</summary>

The inscribed circle is the largest one that fits inside and touches all three sides. Its radius is the area divided by half the perimeter. The circumscribed circle goes through the three corners. Its radius is a ÷ (2 × sin A).

</details>
