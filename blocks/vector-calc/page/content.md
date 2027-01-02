## How to use it

Type vector **a** and, for most operations, vector **b**. With "Everything" you see all results that fit your input. Choose one operation to see its steps.

| Operation | Result |
| --- | --- |
| Add, subtract | a + b, a - b |
| Scale | the scalar times a |
| Dot product | a · b, one number |
| Cross product | a × b in this order, for 3 numbers, with the areas of the parallelogram and the triangle. For 2 numbers only the z-component |
| Magnitude, unit vector | the length of each vector, and the vector of length 1 in the same direction |
| Angle | between a and b, in degrees and radians |
| Projection | of a on b: as a vector, as a number, and the part of a perpendicular to b |
| Distance | the length of a - b |
| Scalar triple product | a · (b × c), and the volume of the parallelepiped |

The first lines of the result show your vectors as they were read. Check them if you pasted something unusual.

## Ways to write a vector

- With commas: `1, 2, 3` or `(1,2,3)`
- With spaces: `1 2 3` or `[1 2 3]`
- With semicolons, for decimal commas: `1,5; 2,5`
- With unit vectors: `2i - 3j + k`. A missing letter counts as 0.

One pair of brackets `( )`, `[ ]`, `< >` or `{ }` is fine. The numbers can be whole numbers, decimals, fractions such as `1/3`, or `1.6e-19`.

## Example

For a = (1, 2, 3) and b = (4, 5, 6):

- a · b = 1×4 + 2×5 + 3×6 = 32
- |a| = √14 and |b| = √77
- cos θ = 32 ÷ (√14 × √77) ≈ 0.97463, so the angle is about 12.933°
- a × b = (2×6 - 3×5, 3×4 - 1×6, 1×5 - 2×4) = (-3, 6, -3)
- The projection of a on b is 32/77 × (4, 5, 6) ≈ (1.6623, 2.0779, 2.4935)

## Limits

- Each vector has 2 to 10 numbers, in at most 1000 characters. Both vectors need the same length.
- There are two exceptions, both with a note. For the cross product and the triple product, a vector of 2 numbers next to one of 3 gets a 0 as its third number. A vector written with only i and j gets 0k when the other one has 3 numbers.
- A number has at most 30 digits, and is 0 or between 1e-50 and 1e50 in size.
- Rounded decimals have 10 digits and follow a ≈ sign. Long exact forms are left out.
- Roots and π are not read as input. Complex vectors, matrices and vector calculus are not supported.

## Questions

<details>
<summary>Why is b × a not the same as a × b?</summary>

The cross product follows the right-hand rule, so swapping the vectors turns the result around: b × a = -(a × b). This tool always calculates a × b in the order of the fields.

</details>

<details>
<summary>Why is the cross product of 2D vectors one number?</summary>

Two vectors in the xy-plane have a cross product that points straight up or down, along z. Only that component can differ from 0, so the result is that number. Its sign tells you whether b lies counterclockwise (+) or clockwise (-) from a.

</details>

<details>
<summary>What is the difference between scalar and vector projection?</summary>

The vector projection is the part of a that lies along b. The scalar projection is its length, with a minus sign if it points against b. Both are on b; swap the fields for the projection of b on a.

</details>

<details>
<summary>How do I enter decimal commas?</summary>

Put semicolons between the numbers: `1,5; 2,5`. Without them, `1,5` is the vector (1, 5). Input such as `1,5, 2,5` is refused, because it is not clear which commas are decimal commas.

</details>

<details>
<summary>Why does the zero vector give an error?</summary>

The zero vector has no direction. So it has no unit vector and no angle with another vector, and nothing can be projected on it. Its length and its products are 0 as usual.

</details>
