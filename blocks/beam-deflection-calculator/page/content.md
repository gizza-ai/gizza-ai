## Examples

| Beam and load | Largest deflection | Largest moment |
|---|---|---|
| Simply supported, 6 m, `5 kN/m`, 210 GPa, 8500 cm⁴ | 4.72689 mm at 3 m | 22.5 kN·m |
| Simply supported, 6 m, `10 kN at 2 m; 5 kN/m`, 200 GPa, 8196 cm⁴ | 7.49309 mm at 2.91489 m | 33.6111 kN·m |
| Cantilever, 3 m, `8 kN at free end`, 210 GPa, 3200 cm⁴ | 10.7143 mm at the free end | −24 kN·m |
| Fixed at both ends, 8 m, `12 kN/m`, 200 GPa, 8196 cm⁴ | 7.80869 mm at 4 m | −64 kN·m |
| Simply supported, 12 ft, `80 lb/ft`, 1600 ksi, 1.5 x 9.25 in | 0.235799 in at 6 ft | 1440 lb·ft |

You also get the support reactions, the largest shear, the slopes at the ends, and the bending stress. The shear, bending moment and deflection diagrams can be downloaded as an SVG picture.

## How to enter loads

Write one load per line, or separate them with semicolons. There can be up to 20. The unit decides what kind of load it is, so a unit is required.

| Load | Write | Units |
|---|---|---|
| Point load | `10 kN at 2 m` | N, kN, MN, lb, kip, kg (as a weight) |
| Uniform load on the whole beam | `5 kN/m` | N/m, kN/m, N/mm, lb/ft, lb/in, kip/ft, plf, klf |
| Uniform load on a part | `5 kN/m from 1 m to 3 m` | same |
| Triangular or trapezoidal load | `0 to 6 kN/m`, or `2 to 6 kN/m from 1 m to 3 m` | same |
| Moment | `4 kNm clockwise at 2 m` | N·m, kN·m, lb-ft, kip-ft, lb-in |

- **Direction:** loads act down. For an upward load, add `up`.
- **Positions** are measured from the left end. This is the fixed end of a cantilever and of a propped cantilever. You can also write `midspan`, `L/3` or `1 m from the free end`.
- A point load without a position goes to midspan, or to the free end of a cantilever, with a note.
- **Loads per area**, such as 3 kN/m², must first be multiplied by the width that the beam carries. A joist every 0.4 m carries 3 × 0.4 = 1.2 kN/m.
- **Self-weight** is not included. Add it as a uniform load.

## The beam

- **Elastic modulus E:** a number with GPa, MPa, N/mm2, Pa, psi or ksi, or `steel` (200 GPa, or 29000 ksi with imperial units) or `aluminum` (70 GPa or 10100 ksi).
- **Section:** the second moment of area with a unit, such as `8196 cm4` or `285 in4`, or a shape:
  - `rectangle 50 x 200 mm`: width x depth, where the depth is vertical
  - `round 40 mm` and `square 50 mm`: solid
  - `tube 60 x 3 mm`: outside diameter x wall
  - `box 100 x 200 x 5 mm`: width x depth x wall, with sharp corners
- **Depth:** only for a second moment of area, to get the bending stress. The bending axis is taken at half the depth.
- Without E or a section, you get the reactions, shear and moment, and the deflection as a number to divide by EI.

## Formulas

*P* is a point load, *w* a load per length, *L* the span, *E* the elastic modulus and *I* the second moment of area.

| Beam | Load | Largest deflection | Largest moment |
|---|---|---|---|
| Simply supported | P at midspan | PL³ / 48EI | PL / 4 |
| Simply supported | uniform w | 5wL⁴ / 384EI | wL² / 8 |
| Cantilever | P at the free end | PL³ / 3EI | −PL |
| Cantilever | uniform w | wL⁴ / 8EI | −wL² / 2 |
| Fixed at both ends | P at midspan | PL³ / 192EI | ±PL / 8 |
| Fixed at both ends | uniform w | wL⁴ / 384EI | −wL² / 12 |
| Propped cantilever | uniform w | wL⁴ / 185EI | −wL² / 8 |

Positive moments are sagging: they stretch the bottom of the beam. For several loads, the calculator adds the exact curves of all loads and then finds the largest values. These are usually not the sum of the separate maximums, because those are at different places.

**Worked example:** a steel beam with a span of 6 m carries 5 kN/m. E is 210 GPa and I is 8500 cm⁴ = 0.000085 m⁴, so EI is 17,850,000 N·m². The deflection is 5 × 5000 × 6⁴ / (384 × 17,850,000) = 0.0047269 m, or 4.73 mm. The moment is 5 × 6² / 8 = 22.5 kN·m.

## If something can be read in two ways

- **`1,500 N`** could be 1500 or 1.5, so it is an error. `12,5 kN` is read as 12.5, with a note.
- **`-10 kN`** could be down or up. Write `10 kN` or `10 kN up`.
- **`10 kN uniform`** could be the total or per meter. Write `10 kN/m`, or divide the total by the length.
- **`triangular 6 kN/m`** does not say which end is loaded most. Write `0 to 6 kN/m` or `6 to 0 kN/m`.
- **`5 t`** could be metric, short or long tons. Use kN or lb.
- **A position without a unit** has the unit of the span. With a span of `6000 mm`, the position `2` is an error, because it could be 2 mm or 2 m.
- **A moment without a direction** is read as clockwise, with a note. Together with other loads, the direction is required.
- **`2 x 10 in`** is used as the real size. A dry piece of lumber sold as 2x10 is 1.5 x 9.25 in.

## Limits

- One span with a constant section. Beams on three or more supports, frames, springs and hinges are not possible.
- The formulas are for linear elastic material and small deflections. Shear deformation is ignored; it matters if the span is less than about 10 times the depth, and the result has a note then.
- Strength and buckling are not checked. Have a structural engineer verify a real structure.
- Spans from 0.001 mm to 1000 m, an overhang up to 10 times the span, E from 0.1 MPa to 2000 GPa, 20 loads, 1000 characters for the loads and 60 for every other field.
- Results have 6 significant digits.

## FAQ

<details>
<summary>What deflection is allowed?</summary>

That depends on the building code and the use. L/360 is common for floors under live load, L/240 for the total load and L/180 for some roofs. Enter the limit from your code, and the result shows if it is met. Check if your code uses twice the length for cantilevers.

</details>

<details>
<summary>Where do I find the second moment of area of an I-beam?</summary>

In the table of the manufacturer or of the standard, for the strong axis. It is called Ix in American tables and Iy in many European ones. Enter it with its unit, for example `8196 cm4` for a UB 305 x 127 x 42 or `285 in4` for a W12x35. Profile names are not built in. Do not enter the section modulus, which is in cm³ or in³.

</details>

<details>
<summary>Why is the largest deflection not under the load?</summary>

If a point load is not at midspan, the beam deflects most between the load and the middle of the span. The result shows the exact position. To see the deflection under the load, enter its position in the position field.

</details>

<details>
<summary>Is a real beam fixed or simply supported?</summary>

Most beams that rest on walls or are bolted through the web are close to simply supported. Fixed ends need a connection that prevents any rotation. If you are not sure, simply supported gives the larger deflection for the same load.

</details>

<details>
<summary>Why do the diagrams show the moment above the line?</summary>

Here sagging moments are positive and drawn upward, as in most American books. Many European books draw the moment on the side in tension, so the same diagram is upside down there. The values are the same.

</details>

<details>
<summary>What does a negative reaction mean?</summary>

The result says "down" for such a reaction: the support has to hold the beam down, for example because of a heavy load on an overhang. Without an anchor, the beam would tip.

</details>
