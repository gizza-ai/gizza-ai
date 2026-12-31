## About the geometry calculator

This free geometry calculator works out the key measures of a shape from its
dimensions. Choose a shape, fill in the dimensions that shape needs, and it
returns:

- **2D shapes** — the **area** and the **perimeter**.
- **3D shapes** — the **surface area** and the **volume**.

Everything runs locally in your browser. Nothing is uploaded to a server, and it
works offline once the page has loaded.

### Supported shapes

**2D (area + perimeter)**

- **Square** — `side`
- **Rectangle** — `width`, `height`
- **Triangle** — `base`, `height` (for the area); add `side_a`, `side_b`,
  `side_c` to also get the perimeter (the base is one of those three sides)
- **Circle** — `radius`
- **Ellipse** — `radius_a`, `radius_b` (the two semi-axes, in either order)
- **Trapezoid** — `base`, `top` (the two parallel sides, in either order),
  `height`; add `side_a`, `side_b` (the legs) for
  the perimeter
- **Parallelogram** — `base`, `side_a` (slant side, at least as long as the
  height), `height`
- **Regular polygon** — `sides` (how many, from 3 to 1,000,000,000,000,000), `side`
  (edge length)

**3D (surface area + volume)**

- **Cube** — `side`
- **Rectangular prism / box** — `width`, `height`, `length`
- **Sphere** — `radius`
- **Cylinder** — `radius`, `height`
- **Cone** — `radius`, `height`
- **Pyramid** (square base) — `base`, `height`

### Units

The calculator is unit-agnostic: enter every dimension in the same unit and the
results follow. Lengths come back in that unit, areas in unit² and volumes in
unit³ — the JSON marks each value's `unit` suffix (`""`, `²`, `³`), and the
summary writes it out, as in `area = 12 units²`.

### Examples

- **Circle**, `radius = 2` → area `12.566371`, perimeter `12.566371`
- **Rectangle**, `width = 3`, `height = 4` → area `12`, perimeter `14`
- **Sphere**, `radius = 3` → surface area `113.097336`, volume `113.097336`
- **Cylinder**, `radius = 2`, `height = 5` → volume `62.831853`

### How the values are computed

Standard formulas are used throughout — for example circle area is `π·r²`,
cylinder volume is `π·r²·h`, sphere volume is `(4/3)·π·r³`, and the regular
polygon area is `(n·s²) / (4·tan(π/n))`. The ellipse perimeter has no simple
formula; it is computed from the complete elliptic integral, not estimated.

Results are rounded to six decimal places. Results below 0.1 keep six significant
figures instead, so a sphere of radius `0.01` has volume `0.00000418879` rather
than zero. Very small numbers may appear as `4.18879e-6`, which means
4.18879 × 10⁻⁶. A result too large or too small to calculate is an error.

Lengths that cannot belong to one shape are rejected: triangle sides that break
the triangle inequality or do not match the base and height, a slanted side
shorter than the height, or trapezoid legs that cannot join the two parallel
sides. Differences of up to 5% between the sides and the base and height are
accepted, to allow for rounded measurements.

### FAQ

<details>
<summary>Which dimensions do I enter?</summary>

Only the ones the chosen shape uses — the rest
are ignored. The field labels list which shape each dimension belongs to.

</details>

<details>
<summary>Why is my triangle perimeter missing?</summary>

The perimeter needs all three sides
(`side_a`, `side_b`, `side_c`). With only `base` and `height` you still get the
area. If you enter one or two sides, the summary says which are missing. The
three sides alone are not enough: `base` and `height` are always required.

</details>

<details>
<summary>Is it free and private?</summary>

Yes. Your input never leaves your device, and it
works offline.

</details>
