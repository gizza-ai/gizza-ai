## How to use it

1. Enter **one division**. With the dividend first: `1234 / 5`, `1234 ÷ 5`, `1234 : 5` or `1234 divided by 5`. With the divisor first, as in the long division layout: `5)1234`, `5 | 1234` or `5 into 1234`.
2. Choose how many **decimals** the written work goes on to. With `0` it stops at the remainder.

The result has the quotient and remainder, the decimal result, the fraction in lowest terms, a check, the long division as you would write it on paper, and each step in words.

## Example

1234 ÷ 5 with the written work stopped at the remainder:

```
     246
   _____
5 ) 1234
   −10
    --
     23
    −20
     --
      34
     −30
      --
       4
```

- **Divide:** 12 ÷ 5 gives 2. **Multiply:** 2 × 5 = 10. **Subtract:** 12 − 10 = 2. **Bring down** the 3: 23.
- 23 ÷ 5 gives 4, 4 × 5 = 20, 23 − 20 = 3. Bring down the 4: 34.
- 34 ÷ 5 gives 6, 6 × 5 = 30, 34 − 30 = 4.

So 1234 ÷ 5 = **246 remainder 4**. Check: 5 × 246 + 4 = 1234. To go on, write a decimal point and bring down a 0: 40 ÷ 5 = 8, so the decimal result is **246.8**.

## Limits

- Whole numbers and decimals of at most 30 digits each, including the digits after the decimal point. Negative numbers are fine.
- One division of two numbers, at most 200 characters. Sentences, units, more than two numbers and 0 as the divisor are refused.
- No fractions as input (`1/2 ÷ 3`), polynomials or other number bases.
- The decimal result has at most 200 decimals. A longer one is cut off, not rounded, and the length of its repeating part is given up to 1,000,000,000 digits.
- The written work goes on to at most 100 decimals, 20 if you do not change it. A note says so when it stops before the end.
- The remainder is only given for two whole numbers.
- `:` is read as a division sign, not as a time or a ratio. `|` and `into` are read with the divisor first. A note says so each time.
- `1,234` is read as 1234, `1.234` as 1.234 and `12,5` as 12.5, each with a note. `2000,000` and numbers with spaces, such as `1 234`, are refused.

## Questions

<details>
<summary>What do the brackets in 0.58(3) mean?</summary>

The digits in brackets repeat without end: 0.58(3) is 0.58333… Another way to write it is a line above the 3. In the same way, 22 ÷ 7 = 3.(142857) is 3.142857142857…

</details>

<details>
<summary>How do you see that a decimal repeats?</summary>

Look at what is left after each subtraction. If the same number is left a second time after the decimal point, all following steps are the same as before, so the digits repeat. In 7 ÷ 12, 4 is left after two decimals and again after three.

</details>

<details>
<summary>How do you divide by a decimal?</summary>

Move the decimal point of both numbers the same number of places to the right, until the divisor is a whole number. The answer does not change. 12.5 ÷ 0.25 becomes 1250 ÷ 25 = 50.

</details>

<details>
<summary>What is the remainder of a negative number?</summary>

There are two conventions. This calculator rounds the quotient toward 0, so −17 ÷ 5 = −3 remainder −2. If the remainder must not be negative, the answer is −4 remainder 3. Both are right, because 5 × (−3) − 2 and 5 × (−4) + 3 are both −17. A note shows the other answer.

</details>

<details>
<summary>Why are there spaces between the digits in some layouts?</summary>

When the work goes past the decimal point, each digit gets two columns, so that the point has its own place and all digits still stand exactly under each other.

</details>

<details>
<summary>Where is the step for a 0 in the quotient?</summary>

When the divisor does not go into the number, the quotient gets a 0 and the next digit is brought down at once. The list of steps says so, and the layout leaves out the row with − 0.

</details>
