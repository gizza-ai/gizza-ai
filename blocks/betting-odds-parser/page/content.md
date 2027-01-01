## Examples

**One value.** `5/2` is **3.50** decimal, **+250** American and an implied probability of **28.57%**. A stake of 100 wins 250, so 350 comes back.

**A market.** Both sides of a bet cost -110. Each has an implied probability of 52.38%, together **104.76%**. The 4.76% above 100% is the overround. Without it, both sides have a probability of 50% and fair odds of **2.00**.

**A parlay.** Legs at 2.10, 5/4 and -120 are 2.10 × 2.25 × 1.8333 = **8.6625** together. A stake of 10 returns 86.63.

## The forms of odds

In this table, d is the decimal price, and d - 1 is the profit for every 1 staked.

| Form | What it says | Formula | 5/2 | -120 | 1/4 |
|---|---|---|---|---|---|
| Decimal | total return per 1 staked | d | 3.50 | 1.8333 | 1.25 |
| Fractional | profit / stake | d - 1 | 5/2 | 5/6 | 1/4 |
| American, d of 2 or more | profit on 100 | +100 × (d - 1) | +250 | | |
| American, d below 2 | stake that wins 100 | -100 / (d - 1) | | -120 | -400 |
| Hong Kong | profit per 1 staked | d - 1 | 2.50 | 0.8333 | 0.25 |
| Indonesian | American / 100 | d - 1, or -1 / (d - 1) below evens | 2.50 | -1.20 | -4.00 |
| Malay | never above 1 | d - 1, or -1 / (d - 1) above evens | -0.40 | 0.8333 | 0.25 |
| Implied probability | chance at which the bet breaks even | 1 / d | 28.57% | 54.55% | 80.00% |

## What to enter

- **Values:** `5/2`, `5 to 2`, `3.50`, `+250`, `-120`, `evens`, `40%` or `1 in 5`. `6/4 on` is 4/6.
- **Lists:** one value per line, or semicolons between them. Commas and spaces work if they are clear.
- **Names:** put them before a colon, such as `Home: 2.10`. A name can be a number: `1: 2.10`, `X: 3.40`, `2: 3.60`.
- **Form of plain numbers:** choose it if your numbers are Hong Kong, Indonesian or Malay odds, or American odds without a sign. Fractions, percentages and evens are always read as they are written. Only with "Probability" a fraction such as `1/4` is a probability.
- **Form of one value:** you can also write it before the value, such as `Malay: -0.5`.
- **Stake:** the amount for each bet, or for the whole parlay.

### Input that can be read in two ways

- **`2.5`** is read as decimal odds, with a note. It could also be Hong Kong odds.
- **`150`** is an error, because it could be +150, -150 or 150.0 decimal.
- **`0.5`** is an error, because it could be Hong Kong odds, Malay odds or a probability.
- **`-0.5`** is read as Malay odds, with a note. **`-3.5`** is an error: American odds between -100 and +100 do not exist, and a point spread is not odds.
- **`5:2`** and **`5-2`** are read as 5/2, with a note: profit first, stake second. **`12:30`** is an error, because it looks like a time.
- **`Team 1:2.10`** is read as Team 1 with odds of 2.10. **`Team 1:2`** and **`1: 2`** are errors, because 1:2 is also a fraction. Write `Team 1: 2.00`.
- **`1/2.10`** is an error. Write a fraction with whole numbers, or only `2.10`. `2.5/1` is read as 2.5 to 1, with a note.
- **`4/1 on`** is 1/4. **`1/4 on`** is an error, because it could mean 1/4 or 4/1.
- **`+250`** is American. With another form chosen it is an error.
- **`2,10`** and **`2.10/3.40`** are errors, because they could be one value or two. `2,10; 3,40` is clear. In square brackets, as in `[2,3]`, every comma separates.
- **`2 1/2`** is an error. Write `5/2`.
- **Stake `1,500`** is read as 1500, with a note. **`1.500`** is an error. A currency is a common symbol or a three-letter ISO code, such as `EUR 100`.

## How it calculates

- **Exact fractions inside.** Only the displayed numbers are rounded, to 4 decimals or to 2 for percentages. Small values get more.
- **Usual fractions.** 1.91 is exactly 91/100, but a bookmaker would print 10/11, which is 1.9091. You see both, and ~ marks the approximate one. It comes from a built-in list of common British prices from 1/100 to 1000/1, and is the nearest by implied probability.
- **American odds are not rounded.** 1.91 is -109.8901. Rounded to -110, the probability changes from 52.36% to 52.38%.
- **Fair odds use proportional scaling.** Every implied probability is divided by their sum. This is the simplest method. The additive, power and Shin methods give other results, mostly for outsiders.
- **Overround and hold** are two ways to state the margin. At 104.76% the overround is 4.76%, and the hold, 1 - 1 / 1.0476, is 4.55% of all stakes.

## Limits

- At most 200 values and 20,000 characters, 50 outcomes in a market, and 2 to 50 legs in a parlay with combined odds up to 10^12.
- Odds from 1/10000 to 1000000/1, and numbers with up to 15 digits.
- A stake above 0, up to 1,000,000,000, with at most 2 decimals and 40 characters, and a total return up to 10^12. The profit is rounded to cents; bookmakers may round down.
- Very long exact fractions of fair odds and parlays (more than 15 digits) are left out.
- Not included: live odds, advice on bets, the size of a bet, each-way bets, Asian handicaps and tax.

## FAQ

<details>
<summary>Is the implied probability the real chance of winning?</summary>

No. It is the chance at which the bet would break even. Bookmakers build in a margin, so the implied probabilities of a market add up to more than 100%. Choose "All outcomes of one market" to remove that margin. The result is still only an estimate based on the bookmaker's prices.

</details>

<details>
<summary>Are -100 and +100 the same?</summary>

Yes. Both mean evens: 2.00 decimal, 1/1, 50%. This converter always shows +100.

</details>

<details>
<summary>Why do the probabilities of my market add up to less than 100%?</summary>

Usually an outcome is missing, such as the draw, or the prices come from different bookmakers. The overround is then negative, and a note says so.

</details>

<details>
<summary>Why is the payout of my parlay different at the bookmaker?</summary>

This converter multiplies the exact odds of the legs. A bookmaker may round each leg or the total, and uses other prices if the legs depend on each other, for example two bets on the same match.

</details>

<details>
<summary>What is the difference between Hong Kong, Indonesian and Malay odds?</summary>

Above evens, Hong Kong and Indonesian odds both show the profit per 1 staked. Below evens, Indonesian odds turn negative and show the stake that wins 1. Malay odds do the opposite: they are positive up to evens and negative above, so they never go beyond 1 or -1.

</details>
