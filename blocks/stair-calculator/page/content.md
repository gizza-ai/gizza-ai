## How to use it

1. Measure the **total rise**: the height from the finished lower floor to the finished upper floor. Include floor coverings that are still to come. Always add the unit: `2700 mm`, `2.7 m`, `108 in`, `9 ft` and `9' 2 1/2"` all work.
2. Enter a **maximum riser**. The number of risers is the total rise divided by it, rounded up. You can also set the **number of risers** yourself; the maximum is then only checked.
3. Enter the **going**, which is the tread depth without the nosing. Leave it empty and enter the **available run** instead to divide that length over the treads.
4. Choose how the stairs end at the top. Usually the upper floor is the last step, so there is one tread fewer than there are risers.

With only the total rise you get a list of possible numbers of risers, for riser heights of 150 to 200 mm. If you enter a total rise, a run and a going, but no maximum riser and no number of risers, the stairs get as many treads as fit in the run.

## Example

The floors are 2700 mm apart, the riser may be 180 mm at most, and the going is 250 mm.

- Risers: 2700 ÷ 180 = 15, each exactly 180 mm
- Treads: 14, because the upper floor is the last step
- Total run: 14 × 250 = 3500 mm
- Stringer length: √(2700² + 3500²) = 4420.4 mm
- Angle: 180 mm up for every 250 mm forward is 35.75°
- Comfort: 2 × 180 + 250 = 610 mm, within the rule of thumb of 600 to 640 mm

In inches: 108 in with risers of at most 7 3/4 in and a going of 10 in gives 14 risers of 7.714 in, a run of 130 in and a stringer length of 169.01 in.

## Marking the steps

All risers in a flight are equal. Do not round one riser and repeat it: 14 times 7 11/16 in is 107 5/8 in, which is 3/8 in short of 108 in. The table gives the height of each step from the lower floor, and the nearest mark on a tape (1 mm or 1/16 in). Measure every step from the floor, and no mark is off by more than half of that.

The heights are for the finished top of each tread. When you cut a stringer, take the thickness of the tread off these heights.

## Limits

- One straight flight of 2 to 200 risers. No winders, spirals or landings, and no headroom or structural sizing.
- Total rise and run from 20 mm to 200 m. Riser and going from 10 mm to 1000 mm. These bounds only catch a wrong unit; they are not rules for stairs.
- One length per field, at most 60 characters and 6 decimals. Results have at most 3 decimals.
- A length that can be read in two ways, such as `7,714 in` or `2.700 mm`, is refused.
- **There are no building code limits in this tool.** They differ by country, type of building and year. Look up the maximum riser and minimum going that apply to you, and check the result against the local building code.

## Questions

<details>
<summary>Why is there one tread fewer than there are risers?</summary>

The last riser brings you onto the upper floor, and that floor takes the place of a tread. If your stairs have a top tread level with the floor, choose "A top tread is level with the floor". Then both numbers are equal and the run is one going longer.

</details>

<details>
<summary>Which length do I need for the stringer board?</summary>

The stringer length is the straight line √(rise² + run²), from the floor at the first riser to the edge of the upper floor. Some guides measure along the step corners instead, which is treads × √(riser² + going²). The result shows both. The board itself must be longer than either, because of its width and the cuts at the ends.

</details>

<details>
<summary>What is the comfort rule of 600 to 640 mm?</summary>

It is a rule of thumb from the French architect Blondel: two risers plus one going should be about one walking step. Books and countries use slightly different ranges, so a result just outside it is not wrong, and a result within it does not mean that the stairs meet the building code.

</details>

<details>
<summary>What is the difference between going and tread depth?</summary>

The going is measured horizontally from the front of one step to the front of the next. A tread with a nosing sticks out over the step below, so the board is deeper than the going. The run depends only on the going.

</details>

<details>
<summary>Why do I get one riser more than I expected?</summary>

The maximum riser is exact. At 108 in, 14 risers are 7.7143 in each, which is just over a maximum of 7.714 in, so the result has 15. A note tells you when this happens; set the number of risers yourself if the maximum was rounded.

</details>
