## How to use it

1. Enter the main numbers: how many you pick, then how many there are, such as `5 of 69` or `6/49`.
2. Choose the kind of bonus ball. The two kinds give different odds.
3. For a second pool, enter its format, such as `1 of 26`. For a bonus ball from the same pool, enter how many are drawn, usually `1`.
4. To get the chance of any prize, list the tiers that pay, such as `5+1, 5+0, 4+1`.

You find the format and the paying tiers in the rules of the game. Game names are not built in, because formats change.

## Which kind of bonus ball?

| | Second pool | Same pool |
|---|---|---|
| Your ticket | You also pick a bonus number | You pick only main numbers |
| The draw | From a separate set of balls | An extra ball from the main numbers that are left |
| Examples | Powerball, EuroMillions | Many 6/49 games, UK Lotto |
| For the jackpot | The bonus must match too | Only the main numbers count |

## Reading the result

- **Match** `4 + 1` means exactly four main numbers and exactly one bonus number. `0 + 1` is the bonus ball alone, without any main number.
- **Ways** is the number of different tickets with that result.
- **1 in N** is the chance as one out of N tickets. The odds against are N − 1 to 1: a chance of 1 in 10 is odds of 9 to 1.
- **The second table** counts only main numbers, with or without the bonus. Use it for prizes that ignore the bonus ball, such as three numbers in a 6/49 game.

## Formulas

C(n, k) is the number of ways to choose k numbers out of n. For a ticket with k of n main numbers:

- **All tickets** = C(n, k), times C(s, p) if you also pick p of s numbers from a second pool.
- **Exactly m main numbers** = C(k, m) × C(n − k, k − m) tickets.
- **With exactly b from a second pool** = the same, times C(p, b) × C(s − p, p − b).
- **With exactly b of B bonus balls from the same pool** = C(k, m) × C(B, b) × C(n − k − B, k − m − b).

**Worked example:** four main numbers and the bonus ball, in a lottery with 5 of 69 plus 1 of 26. There are C(69, 5) × 26 = 11,238,513 × 26 = 292,201,338 tickets. C(5, 4) × C(64, 1) × 1 = 5 × 64 = 320 of them match. The chance is 320 / 292,201,338, or 1 in 913,129.18.

| Format | Jackpot |
|---|---|
| 6 of 49 | 1 in 13,983,816 |
| 6 of 59 | 1 in 45,057,474 |
| 5 of 50 plus 2 of 12 | 1 in 139,838,160 |
| 5 of 70 plus 1 of 24 | 1 in 290,472,336 |
| 5 of 69 plus 1 of 26 | 1 in 292,201,338 |

## What you can enter

- **Formats:** `5 of 69`, `5/69`, `5 from 69` or `5 out of 69`. The number you pick comes first. A pool from 0 to 9 has ten numbers, so write `1 of 10`.
- **Paying tiers:** main + bonus, with commas, semicolons or new lines between them. List every tier: `3+` and `3-6` are errors.
- **A tier without a plus:** `4` covers four main numbers with or without the bonus ball, and a note says so unless you also list every `4` with a bonus. Write `4+0` if only the result without the bonus pays.

## Limits

- You can pick 1 to 20 main numbers and 1 to 10 from a second pool, each from at most 100. At most 10 bonus balls can come from the same pool.
- The paying tiers can have at most 3,000 characters, the other fields 100.
- The calculation is for one ticket in one draw, where as many numbers are drawn as you pick. Keno, where more are drawn, is not covered.
- All counts are exact. Percentages are rounded to four significant digits, with more near 100%. N in "1 in N" has two decimals, or four below 10, unless it is a whole number.
- Not included: prize amounts, expected value, taxes, multipliers, several tickets or draws, and choosing numbers.

## FAQ

<details>
<summary>Why are the odds of the bonus ball alone not 1 in 26?</summary>

With 1 of 26, the chance to match the bonus ball is 1 in 26. That includes tickets that also match main numbers, and those belong to other tiers. The tier `0 + 1` counts only tickets without any main number, so its chance is smaller: 1 in 38.32 with 5 of 69.

</details>

<details>
<summary>Is 1 in 100 the same as odds of 100 to 1?</summary>

No. A chance of 1 in 100 means one win for 99 losses, so the odds are 99 to 1 against. For a jackpot the difference is tiny, but for small prizes it is not: 1 in 5 is 4 to 1.

</details>

<details>
<summary>How do I get the overall odds of winning something?</summary>

List all tiers that pay a prize. The result adds up their tickets and divides by all tickets. For 5 of 69 plus 1 of 26 with its nine paying tiers, that is 1 in 24.87. You cannot add the N values themselves.

</details>

<details>
<summary>My lottery has two bonus balls or two supplementary numbers. What do I enter?</summary>

If you pick two numbers from a separate set, choose the second pool and enter for example `2 of 12`. If two extra balls are drawn from the main numbers, choose the same pool and enter `2`.

</details>

<details>
<summary>Do some numbers have a better chance than others?</summary>

No. In a fair draw every combination has the same chance, whatever was drawn before. That is why the format is enough to calculate the odds.

</details>
