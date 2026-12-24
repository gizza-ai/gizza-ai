## Examples

| Roll | Dice notation | Average | Chance |
|---|---|---|---|
| Three six-sided dice | `3d6` | 10.5 | 10 and 11 are the most likely, 12.5% each |
| Four d6, drop the lowest | `4d6dl1` | 12.2446 | 15 or more: 23.1481% |
| Advantage with a bonus of 5 | `2d20kh1 + 5` | 18.825 | 15 or more: 79.75% |
| Disadvantage with a bonus of 5 | `2d20kl1 + 5` | 12.175 | 15 or more: 30.25% |
| Eight d6 | `8d6` | 28 | 28 or more: 54.0472% |
| Mixed dice | `2d6 + 1d8 + 3` | 14.5 | 14 and 15 are the most likely |
| Four Fate dice | `4dF` | 0 | 2 or more: 18.5185% |

The tool counts all outcomes and does not simulate rolls, so the chances are exact. For 4d6 there are 6 × 6 × 6 × 6 = 1296 outcomes. In 21 of them the three highest dice are all sixes, so an 18 has a chance of 21 ÷ 1296 = 1.62%.

## Dice notation

| Write | Meaning |
|---|---|
| `3d6` | Roll 3 dice with 6 faces and add them |
| `d20` | One die with 20 faces |
| `d%` | One die with 100 faces |
| `4dF` | Four Fate dice with the faces -1, 0 and 1 |
| `4d6kh3` | Keep the highest 3 |
| `2d20kl1` | Keep the lowest 1 |
| `4d6dl1` | Drop the lowest 1 |
| `4d6dh1` | Drop the highest 1 |
| `5d6dl1dh1` | Drop the lowest 1 and the highest 1 |
| `2d6 + 1d8 - 1` | Add and subtract dice or numbers |
| `5d4*10` | Multiply the total by 10 |

Upper and lower case are the same, and spaces between parts are ignored. The first line of the result shows how your roll was read.

### Notation with two meanings

These are read the usual way, and a note says so:

- `4d6d1` drops the lowest die, and `4d6k3` keeps the highest 3.
- `2d20kh` without a number keeps 1. Do not mix up `k1` with the digit one, which keeps the highest, and `kl` with the letter L, which keeps the lowest.
- `d66` is a die with 66 faces. For the d66 of tabletop games, write `1d6*10 + 1d6`.
- `2*3d6` doubles the total of one roll. To roll twice, write `6d6`.
- Keep and drop apply only to the dice directly before them: in `1d8 + 1d6kh1` nothing is dropped.

These are refused with an explanation: `5d4x10` (multiply or explode), `5d10>=8` (compare the total or count dice), `2d6/2` (round up or down), `4d6r1` (one reroll or several), and `4d6kh3dl1` (keep and drop on the same dice).

## The result

- **Exactly** is the chance of this total, **at least** of this total or more, **at most** of this total or less.
- **Ways** is the number of outcomes with this total. It is left out if there are more than 2^53 outcomes.
- With a **target**, the five possible comparisons are listed. Add bonuses to the roll, not to the target.
- Chances have 4 decimals. Very small ones are written like `1.531e-76%`, and `>99.9999%` means almost certain.
- If more totals are possible than you want to list, the table has the most likely ones. The statistics always use all of them.

## Limits

- 100 dice in all, each with at most 1000 faces.
- With keep or drop: 20 dice in all, each with at most 100 faces.
- The highest total can be at most 10000 above the lowest. Numbers in a roll can be at most 1000000, and the roll can have 200 characters.
- Targets from -1000000000 to 1000000000, and at most 10001 listed totals.
- Only whole numbers, without thousands separators.
- No exploding dice, rerolls, counting of successes, division or brackets.
- Special rules for a natural 1 or 20 are not considered. All dice are fair and independent.

## FAQ

<details>
<summary>How much does advantage help?</summary>

It depends on the number you need. For 15 or more on the die, one d20 has a chance of 30%, advantage (`2d20kh1`) 51% and disadvantage (`2d20kl1`) 9%. The average goes from 10.5 to 13.825 with advantage, and to 7.175 with disadvantage.

</details>

<details>
<summary>What is the average of 4d6 drop lowest?</summary>

12.2446, compared with 10.5 for 3d6. The most likely total is 13. An 18 has a chance of 1.6204%, three and a half times as much as with 3d6.

</details>

<details>
<summary>How is the probability of a dice sum calculated?</summary>

Start with one die, where every face has one way. For each further die, the ways to reach a total are the sum of the ways to reach that total minus 1, minus 2, and so on up to the number of faces. Divide by the number of all outcomes. For 2d6 there are 6 ways to get 7, so the chance is 6 ÷ 36 = 16.67%.

</details>

<details>
<summary>Is a 0 on a ten-sided die 0 or 10?</summary>

Here it is 10, because all faces are counted from 1. For a d10 from 0 to 9, write `1d10 - 1`. In the same way, d% goes from 1 to 100.

</details>

<details>
<summary>What do average and standard deviation tell me?</summary>

If you roll very often, the mean of your totals approaches the average. The standard deviation shows how far single rolls are usually away from it. 2d6 and 1d11 + 1 both average 7, but 2d6 has 2.4152 and 1d11 + 1 has 3.1623, so 2d6 is more predictable.

</details>

<details>
<summary>Can I compare two characters rolling against each other?</summary>

Yes. Subtract one roll from the other, such as `1d20 + 5 - 1d20 - 2`, and enter 1 as the target. "At least 1" is then the chance that the first one is higher, and "exactly 0" is a tie.

</details>
