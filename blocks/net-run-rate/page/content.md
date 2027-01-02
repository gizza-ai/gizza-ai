## How to use it

1. Enter one match per line: the score and overs of **your team first**, then those of the opponent. It does not matter who batted first.
2. Enter the overs per innings: 20 for a T20, 50 for a one-day international, or another whole number up to 65.
3. Read the net run rate of the tournament at the top, and of each match below it.

## How net run rate is calculated

**NRR = all runs scored ÷ all overs faced − all runs conceded ÷ all overs bowled**

- **All out:** a side that was all out counts as having faced its full overs, not the overs that it lasted.
- **Overs:** 47.2 is 47 overs and 2 balls, so 47.333 overs in the calculation.
- **Tournament:** the runs and overs of all matches are added up first. The average of the match figures is a different number, and not the official one.

**Worked example:** a team makes 287/6 in 50 overs against 243/8 in 50, and then 265/8 in 50 against 267/5 in 47.2.

- For: 287 + 265 = 552 runs in 100 overs, which is 5.520 an over.
- Against: 243 + 267 = 510 runs in 97.333 overs, which is 5.240 an over.
- The net run rate is 5.520 − 5.240 = +0.280.

## What you can enter

| What | Examples |
|---|---|
| One innings | `287/6 in 50`, `287/6 (50 ov)`, `287 off 50` |
| All out | `127 all out in 25.1`, `127/10 in 25.1`, `127 ao` |
| Between the sides | a comma, a semicolon, a tab or `v` |
| Four columns | `287/6, 50, 243/8, 50` (runs, overs, runs, overs) |
| Shortened match | `149 in 44/44, 150/4 in 26.2/44` |
| Short, but not all out | `267/5 in 47.2`, `267 not all out in 47.2` |
| No result | `no result` |
| Opponent | `v India: 254/6 in 47.2, 253/5 in 50` |
| Only the sums | `Total: 1016 in 238.2, 851 in 250` |

- **Wickets:** `287/6`, `287-6` and the Australian `6/287` are the same. If both numbers are 10 or less, as in `3/8`, the tool cannot know which are the runs and asks you to write the runs alone.
- **Overs:** the digit after the point is 0 to 5. `47.6` and `47.33` are errors. `47.5` is read as 47 overs and 5 balls, and the result says so.
- **Unfinished innings:** an innings that was short of the overs must be all out, or a chase that passed the other score by 1 to 6 runs. Anything else is an error, and the result names the innings that were taken as a chase.
- **Columns:** the order is always runs, overs, runs, overs, with your team first.
- **Totals:** a `Total:` line must be the only line. All-out innings must already be in it with their full overs.

## Limits

- At most 100 matches, 10,000 characters, 200 characters per line and 999 runs per innings. Write numbers without thousands separators.
- It calculates no DLS targets, no required scores for a next match and no league tables. For a table, run it once per team.
- The Hundred is not supported, because it counts balls.
- Do not enter super overs.

## Questions

<details>
<summary>Why is a score such as 243 (47.2 ov) refused?</summary>

It has no wickets and is short of the full overs. Scorecards write an all-out side that way, but many people also leave out the wickets of a successful chase, and the result is different: 127 in 25.1 overs is 5.046 an over, but 127 all out in a 50-over match counts as 127 in 50, which is 2.540. Write `243 all out`, the wickets as in `243/7`, or `243 not all out`. A side that faced its full overs needs none of these.

</details>

<details>
<summary>What do I enter for a match shortened by rain?</summary>

If the target was revised, enter for the side that batted first the **revised target minus 1** and the **revised overs**, not its own score. Enter the real score and overs of the side that batted second. Put the overs a side after a slash, so that an all-out side counts over the right number of overs. For a target of 150 in 44 overs, reached in 26.2 overs: `149 in 44/44, 150/4 in 26.2/44`, or the other way round if your team batted second.

</details>

<details>
<summary>Do matches without a result count?</summary>

No. Leave them out, or write `no result` on the line. An abandoned match that was decided by DLS does count: the side that batted first gets the par score over the overs that the other side faced. Put those overs after the slash too: `140 in 30.2/30.2, 150/3 in 30.2/30.2`.

</details>

<details>
<summary>Why is the tournament figure not the average of my matches?</summary>

Innings have different lengths. A chase that ends after 10 overs counts for 10 overs in the sum, but would weigh as much as a full innings in an average.

</details>

<details>
<summary>Is a tie always zero?</summary>

Yes, if both sides used their full overs or were all out. A super over does not change that, because its runs are not counted.

</details>
