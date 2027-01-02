## How to use it

1. Write the rolls of one game on **one line**, from the first frame on. Use either notation:
   - **Symbols**, as on a score sheet: `X` strike, `/` spare, `-` no pins, `F` foul, and `1` to `9` for pins. Example: `X 7/ 9- X -8 8/ -6 X X X81`.
   - **Pin counts**, one number from 0 to 10 for each roll. Example: `10 7 3 9 0`.
2. Is the game not finished? Stop where you are. You then see the score so far and the highest score you can still reach.
3. For several games, use one line for each. A name with a colon can go in front: `Anna: X 7/ 9-`.

## Example

`X 7/ 9- X -8 8/ -6 X X X81` scores **167**:

| Frame | Rolls | Points | Total |
|---|---|---|---|
| 1 | X | 10 + 7 + 3 = 20 | 20 |
| 2 | 7/ | 10 + 9 = 19 | 39 |
| 3 | 9- | 9 + 0 = 9 | 48 |
| 4 | X | 10 + 0 + 8 = 18 | 66 |
| 5 | -8 | 0 + 8 = 8 | 74 |
| 6 | 8/ | 10 + 0 = 10 | 84 |
| 7 | -6 | 0 + 6 = 6 | 90 |
| 8 | X | 10 + 10 + 10 = 30 | 120 |
| 9 | X | 10 + 10 + 8 = 28 | 148 |
| 10 | X81 | 10 + 8 + 1 = 19 | 167 |

## The rules it uses

This is the traditional scoring of the USBC Playing Rules:

- **Strike:** 10 plus the pins of the next two rolls.
- **Spare:** 10 plus the pins of the next roll.
- **Open frame:** the pins of its two rolls.
- **Tenth frame:** a strike or a spare gives extra rolls, three in total. They only complete the tenth frame and earn no further bonus. After a strike or a spare the pins are set up again.

## Limits

- At most 50 games and 10,000 characters, and names of at most 40 characters.
- Write both rolls of a frame, also a miss: `9-`, not `9`. Groups must be whole frames, so `3 45` is refused.
- Put spaces, commas or `|` between frames or rolls. Symbols also work without any separator.
- Do not mix the notations. `10` next to symbols or next to groups such as `45` can be a strike or 1 and 0, so it is refused. Write `X` or `1-`.
- `/` is never a first roll. `0` and then `10` in one frame is a spare, not a strike.
- Refused with the number of the frame: more pins than are standing, and rolls after the end of the game.
- Refused too: frame numbers, split marks and other text, and one frame on each line.
- Leave out total scores. `167` on its own is refused, and `45` after the rolls is read as two more rolls.
- Not for candlepin, duckpin or five-pin bowling, current-frame scoring, handicaps or averages.

## Questions

<details>
<summary>How is the highest possible score calculated?</summary>

It is the final score if every roll from here takes all the pins that stand: a spare if you are in the middle of a frame, then only strikes. After `X 7/ 9-` you have 48, and seven strike frames of 30 points can follow, so the highest possible score is 48 + 210 = 258.

</details>

<details>
<summary>Why does the score so far leave out my last frames?</summary>

A strike has no points until the next two rolls are known, and a spare until the next roll is known. The score so far counts only complete frames, as on a paper score sheet. The other frames show a `?`, and the result says how many rolls they need.

</details>

<details>
<summary>What does the lowest possible score mean?</summary>

It is the final score if every roll from here takes no pins. It includes the pins of frames that are not complete yet, so it can be higher than the score so far.

</details>

<details>
<summary>How does a foul count?</summary>

Write `F`. A foul counts as a roll with no pins. If it was the first roll of the frame, all ten pins are set up again, so `F/` is a spare.

</details>

<details>
<summary>What is the score of a perfect game?</summary>

Twelve strikes give 300: ten frames of 30 points each. Ten spares that each start with 9 pins, and a last roll of 9, give 190.

</details>
