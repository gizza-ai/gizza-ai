## Examples

| Enter | Prime factorization | Divisors |
|---|---|---|
| `12` | 2² × 3 | 1, 2, 3, 4, 6, 12 |
| `97` | 97 is a prime number | 1, 97 |
| `360` | 2³ × 3² × 5 | 24, with the sum 1170 |
| `1001` | 7 × 11 × 13 | 1, 7, 11, 13, 77, 91, 143, 1001 |
| `600851475143` | 71 × 839 × 1471 × 6857 | 16 |
| `-12` | -1 × 2² × 3 | those of 12 |

## What the result shows

- **Prime factorization** with powers, and written out in full if a prime occurs more than once.
- **Divisors**, also called factors: every positive whole number that divides yours without a remainder, smallest first. 1 and the number itself are included.
- **Sum of divisors**, once including the number itself and once without it. The second is the aliquot sum: for a perfect number such as 28 it equals the number.
- **Euler's totient φ**: how many of the numbers from 1 up to yours share no factor with it other than 1.
- **Division steps**, dividing by the smallest prime each time until 1 is left. This is the same work as a factor tree.

## What you can enter

- **One whole number** at a time, in decimal digits.
- **Grouped digits** such as `1,500`, `1 234 567` or `1'234'567` are read as one number, and a note says so. The groups must have three digits.
- **`1.500` is rejected**, because it could be 1500 or 1.5. Enter `1500`. `12,34,567` is rejected too: leave out the commas.
- **`1e6`** is read as 1000000, with a note.
- **A point followed only by zeros**, as in `360.0` or `1,500.00`, is read as a whole number, with a note.
- **Other decimals such as `2.5`, fractions, hexadecimal numbers and calculations** such as `2^64-1` are not accepted. Work out the value first.

## Limits

- From 1 to 2^128 - 1, which is 340282366920938463463374607431768211455 (39 digits), or the same with a minus sign.
- At most 200 characters of input.
- Most numbers take well under a second. The hardest are products of two primes of about 19 digits each, such as 166676782438531872380713574160202896059: they take up to about 2 seconds here, and up to about 30 seconds, rarely more, in the command-line tool.
- Up to 10,000 divisors are listed, smallest first. If there are more, a note says so. The count and the sum always cover all of them.
- All results are exact. Primes from 3317044064679887385961981 (25 digits) up are identified with the Baillie-PSW test. No composite number is known to pass it, but it is not a proof, and a note says so.

## FAQ

<details>
<summary>How do I find the prime factorization by hand?</summary>

Divide by 2 as often as you can, then by 3, 5, 7 and so on. Stop when the prime you are trying, multiplied by itself, is larger than what is left: the rest is then prime. For 84: 84 ÷ 2 = 42, 42 ÷ 2 = 21, 21 ÷ 3 = 7, and 7 is prime. So 84 = 2² × 3 × 7.

</details>

<details>
<summary>How do I count the divisors from the prime factorization?</summary>

Add one to each exponent and multiply the results. 360 = 2³ × 3² × 5 has the exponents 3, 2 and 1, so it has 4 × 3 × 2 = 24 divisors.

</details>

<details>
<summary>What is the difference between prime factors and divisors?</summary>

A divisor is any whole number that divides yours without a remainder. A prime factor is a divisor that is also prime. 12 has the divisors 1, 2, 3, 4, 6 and 12, but only 2 and 3 are prime.

</details>

<details>
<summary>Is 1 a prime number?</summary>

No. A prime has exactly two divisors, 1 and itself, and 1 has only one. Leaving it out also means that every number has only one prime factorization, apart from the order.

</details>

<details>
<summary>Why can 0 not be factored?</summary>

Every product of primes is at least 1, so none of them gives 0. Every whole number except 0 also divides 0, so there is no list of divisors.

</details>

<details>
<summary>What happens with a negative number?</summary>

The factorization starts with -1, as in -12 = -1 × 2² × 3. The divisors, their sum and the totient are those of the number without the minus sign. In the command-line tool, write `number=-12`, because a bare `-12` is read as an option.

</details>
