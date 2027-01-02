## Example

Turn the point (1, 0, 0) by 90° about the z-axis.

- **Input:** angle `90`, axis `z`, point `(1, 0, 0)`
- **Rotated point:** (0, 1, 0)
- **Quaternion:** x = 0, y = 0, z = 0.7071067812, w = 0.7071067812
- **Matrix:**

| | | |
|---|---|---|
| 0 | -1 | 0 |
| 1 | 0 | 0 |
| 0 | 0 | 1 |

## What to enter

| You want | Angle | Axis | Sequence |
|---|---|---|---|
| A 2D rotation | One angle | Empty | Not used |
| A 3D rotation about x, y or z | One angle | `x`, `y`, `z` or `-z` | Not used |
| A 3D rotation about any axis | One angle | A vector such as `(1, 1, 0)` | Not used |
| Euler angles | Three angles such as `10, 20, 30` | Empty | One of 12 |

- The three angles are **in the order of the sequence**. For ZYX these are yaw, pitch, roll. Write 0 for an angle that is not used.
- An axis that has not the length 1 is scaled to the unit vector, with a note. The axis (0, 0, 0) has no direction, so it is an error.

## Conventions

- **Direction:** the axes are right-handed, and a positive angle turns counterclockwise when the axis points at you. Write a clockwise angle as a negative number.
- **Vectors are columns:** the rotated point is R · p. If your program uses row vectors, p · R, use the transpose.
- **Active (default)** turns the point and keeps the axes. **Passive** turns the axes and keeps the point. That gives the transpose, which is also called the direction cosine matrix. With passive, the quaternion, the axis and the inverse also belong to the passive matrix.
- **Intrinsic (default)** turns about axes that move with the object. For ZYX, R = Rz(a) · Ry(b) · Rx(c).
- **Extrinsic** turns about fixed axes. For ZYX, R = Rx(c) · Ry(b) · Rz(a).
- Intrinsic ZYX with the angles a, b, c is the same as extrinsic XYZ with c, b, a. The result shows this for your angles.
- **Quaternion:** every part has its letter, and w is the real part. The quaternion with all signs changed is the same rotation. The one shown here has a w that is not negative.

## The formulas

- **2D:** the rows are (cos θ, -sin θ) and (sin θ, cos θ).
- **About x:** the rows are (1, 0, 0), (0, cos θ, -sin θ), (0, sin θ, cos θ).
- **About y:** the rows are (cos θ, 0, sin θ), (0, 1, 0), (-sin θ, 0, cos θ).
- **About z:** the rows are (cos θ, -sin θ, 0), (sin θ, cos θ, 0), (0, 0, 1).
- **About a unit axis u:** R = cos θ · I + (1 - cos θ) · u uᵀ + sin θ · [u]ₓ. This is Rodrigues' formula. [u]ₓ has the rows (0, -u₃, u₂), (u₃, 0, -u₁), (-u₂, u₁, 0).

## How to write angles and numbers

- `90`, `-45.5`, `1/3`, `2pi/3` and `sqrt(2)/2` all work. Sums such as `1+2` do not.
- **Units:** an angle without a unit uses the unit you chose. `90 deg` or `1.5 rad` sets it for one angle. If only the last of three angles has a unit, it counts for all three.
- **Pi:** `pi/2` is always in radians. Use it instead of 1.5708 to get exact zeros.
- `1.5708` in degrees gets a note, because it looks like π/2 radians.
- **Commas:** `1,500` as an angle is refused, because it could be 1500 or 1.5. `1,5` and `1.500` are read as 1.5, with a note. For lists with decimal commas, use semicolons: `0,5; 0,5; 0`.
- As a 2D point, `1,500` is (1, 500) and `1 1/2` is (1, 1/2), each with a note.

## Limits

- Angles go up to 1,000,000 degrees or 1000 radians. Minutes and seconds, turns and gradians are not supported.
- Exact values such as √3/2 are shown if every angle is a multiple of 15° and the values are short.
- Other values are rounded to 2 to 12 decimals. A rotated point larger than 10,000 can have fewer decimals, and one smaller than 1 can have more.
- Coordinates go up to 1,000,000,000,000. A number can have 60 characters and 30 digits, and a field 500 characters.
- Rotations are about the origin. For another center, subtract it from the point first and add it again afterwards.

## FAQ

<details>
<summary>Why does my program show the transpose of this matrix?</summary>

It probably turns the axes and not the point, or it uses row vectors. Set the convention to passive, or use the matrix under "Inverse", which is the transpose.

</details>

<details>
<summary>How do I get the same result in SciPy?</summary>

Use `Rotation.from_euler("ZYX", [10, 20, 30], degrees=True).as_matrix()`. SciPy writes intrinsic sequences in upper case and extrinsic ones in lower case. Its `as_quat()` returns x, y, z, w and may give all four numbers with the opposite sign, which is the same rotation.

</details>

<details>
<summary>What is the inverse of a rotation matrix?</summary>

Its transpose: swap rows and columns. It is the rotation by the same angle in the other direction.

</details>

<details>
<summary>Which Euler sequence do I need for yaw, pitch and roll?</summary>

Usually ZYX, intrinsic, with the angles in the order yaw, pitch, roll. This assumes that z is the vertical axis and x points forward. Check the axes of your program, because some games and 3D programs have y as the vertical axis.

</details>

<details>
<summary>Why is the angle in the result different from mine?</summary>

The part "Axis and angle of R" always uses an angle from 0° to 180°. A turn by 270° about z is the same as a turn by 90° about -z.

</details>

<details>
<summary>How do I combine two rotations?</summary>

Multiply their matrices. The rotation that comes first is on the right: R = R2 · R1. The order matters in 3D.

</details>
