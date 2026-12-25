## Example

You have $1,000, the odds are −110 (decimal 1.91), and you think your team wins 55% of the time:

| Result | Part of your bankroll | Amount |
|---|---|---|
| Full Kelly | 5.50% | $55 |
| Half Kelly | 2.75% | $27.50 |
| Quarter Kelly | 1.38% | $13.75 |

At these odds you need to win more than 52.38% of the time. If you think your chance is 50%, the answer is "no bet".

## How it is calculated

- **A bet that loses the whole stake:** Kelly = p − q ÷ b
- **A trade that loses only a part:** Kelly = p ÷ loss − q ÷ gain

Here p is your chance of winning, q = 1 − p, and b is the profit for every 1 you stake (decimal odds minus 1). Gain and loss are parts of the position, so 20% is 0.2. With a loss of 100% both formulas are the same.

This is the size that makes your money grow fastest over many repeated bets. If the result is 0 or negative, there is no edge and the size is 0.

## What you can enter

- **Your chance of winning:** your own estimate, not the chance the odds imply. `55%`, `55`, `0.55` and `11/20` are the same. Without a percent sign, `0.5` is 50% and `1.5` is 1.5%. A bare `1` is refused, because it could be 1% or 100%. The chance must be 0%, or from 0.0001% to 99.9999%.
- **Odds:** decimal `2.10`, American `+110` or `-110`, fractional `11/10` or `3 to 1`, or the price of a contract that pays 1: `40¢` or `40%`. They must be from 1.0001 to 1,000,000 as decimal odds.
- **Gain and loss of a trade:** use these when a loss takes only part of the position, as with a stop-loss. Write them in the odds field, gain first: `20%/10%` is +20% if it wins and −10% if it does not. The gain is from 0.01% to 1,000,000% and the loss from 0.01% to 100%. Keep the percent signs: `20/10` is read as odds of 2 to 1, unless you choose "Gain/loss of a trade" in the list.
- **Bankroll:** all the money you have set aside, such as `$1,000`, `1000 EUR` or `5k`, from 0.0001 to below 10^12. `1,500` is read as 1500. `1.500` is refused, because it could be 1500 or 1.5.
- **Part of full Kelly:** from 0.001 to 1, such as `half`, `1/4`, `0.3` or `30%`. Leave it empty for full Kelly.

Each field takes one number of at most 100 characters, without ranges or exponents. A decimal comma works: `52,4%`.

### Odds that can be read in two ways

- `2` is read as decimal odds: you get 2 back and win 1. For 2 to 1, write `2/1`. A note reminds you.
- `150` is refused. Write `+150`, or choose the notation in the list.
- `3:1` is refused, because traders write 1:3 for a risk of 1 to win 3, and bookmakers mean the opposite. Write what you win first: `3/1`.
- `6-4` is refused, because it could be a range. Write `6/4`.

## Limits

- The result is only as good as your chance of winning. If that is too high, the stake is too high.
- It is for one bet at a time with two outcomes. For several bets at once, stake less on each. Pushes, dead heats and commission are not included; for an exchange, enter the odds after commission.
- For a trade, the position can be more than 100% of your capital. That needs borrowed money, and a price that jumps past your stop-loss can then cost more than you have.
- This is arithmetic, not financial or betting advice.

## FAQ

<details>
<summary>Should I use full Kelly or half Kelly?</summary>

Full Kelly grows fastest only if your chance of winning is exactly right, and the swings are large. Half Kelly keeps about three quarters of the growth with half the stake. With a 55% chance at −110, full Kelly grows 0.14% per bet and half Kelly 0.10%. Because the chance is an estimate, many people use a half or a quarter.

</details>

<details>
<summary>What does a negative Kelly percentage mean?</summary>

You would lose money on average, so do not bet. For example, a 50% chance at −110 gives −5.00%. The break-even line shows how high your chance would have to be.

</details>

<details>
<summary>Why do other calculators give a smaller size for the same trade?</summary>

Many use W − (1 − W) ÷ R, with R the gain divided by the loss. That is the share of your capital to put at risk, not the size of the position. With a 60% chance of +20% and a 40% chance of −20%, it gives 20%. If a loss takes only 20% of the position, a position of 100% puts that 20% at risk. This calculator shows both.

</details>

<details>
<summary>I only know my win rate and my win/loss ratio. What do I enter?</summary>

Enter the ratio as odds, such as `1.5/1`. The result is then the share of your capital to risk. To get the position size, divide it by the part of the position you would lose, or enter the gain and loss as `20%/10%`.

</details>

<details>
<summary>Is it bad to bet more than full Kelly?</summary>

Yes. Above full Kelly the risk goes up and the growth goes down. At about twice full Kelly the growth is close to zero, even though every bet has an edge. That is why this tool does not go above full Kelly.

</details>
