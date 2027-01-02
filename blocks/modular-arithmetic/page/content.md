## What to enter

| You want | Operation | Numbers | Exponent | Modulus | Result |
|---|---|---|---|---|---|
| Greatest common divisor and least common multiple | GCD and LCM | `48, 36, 120` | | | GCD 12, LCM 720 |
| x and y with a·x + b·y = gcd | Extended GCD | `240, 46` | | | gcd 2, x = -9, y = 47 |
| a^b mod m | Power | `7` | `128` | `13` | 3 |
| x with a·x ≡ 1 (mod m) | Inverse | `3` | | `11` | 4 |
| a mod m | Remainder | `-7` | | `3` | 2 |

### Example

7^128 mod 13 is **3**. The number 7^128 has 109 digits, but it is never written out. 128 is 10000000 in binary, so squaring 7 seven times, and reducing modulo 13 each time, is enough: 7, 10, 9, 3, 9, 3, 9, 3.

## Conventions

- **The result of mod is never negative.** It is from 0 to |m| - 1, so -7 mod 3 is 2. In C, C++, Java, JavaScript, Go and Rust, `-7 % 3` is -1. A note tells you when they differ.
- **A negative modulus** gives the same result as the positive one. Python uses the sign of the modulus instead, and a note shows its value.
- **Modulus 0** is an error, because it is a division by 0. **Modulo 1** every result is 0.
- **An inverse exists only if gcd(a, m) = 1.** If not, the result says so and names the common divisor.
- **A negative exponent** means the power of the inverse: 3^-2 mod 11 is 4^2 mod 11 = 5. An inverse is needed here too.
- **0^0** is taken as 1.
- **GCD and LCM** are never negative. gcd(0, 0) is 0, and the LCM of a list with a 0 is 0.
- **Bézout coefficients are not unique.** You see the pair that the extended Euclidean algorithm gives, the check, and the formula for all other pairs.

## How your input is read

Separate a list with commas, semicolons, spaces or new lines. Besides plain digits you can write `0xff`, `2^64`, `2^255-19`, `1e9` and `1e9+7`. The result shows what was read, and a note names a choice between two readings:

- `48,180` in a list is 48 and 180. Where one number is expected, `1,500` is 1500.
- `1,500, 2,000` or `1,500; 2,000` is not accepted, because the commas could have two meanings. Write `1500, 2000`.
- `1.500` is not accepted. Write `1500`. Fractions and decimals have no place here.
- `-2` with exponent 4 is (-2)^4, not -(2^4).
- `010` is ten, not an octal number.

## Limits

- Each number can have 1,250 digits, which is enough for 4096-bit keys. A power with numbers of that size can take several seconds.
- A list can have 1,000 numbers, 20,000 digits in total and 30,000 characters.
- Steps are shown for numbers of up to 50 digits and lists of up to 20 numbers.
- Only whole numbers work, and calculations other than the forms above do not.
- This page is for learning and checking. The calculation time depends on the numbers, so do not use it to handle secret keys.

## FAQ

<details>
<summary>How do I find the GCD and LCM of more than two numbers?</summary>

Put all of them in the list, such as `48, 36, 120`. The GCD is found number by number: gcd(48, 36) = 12, then gcd(12, 120) = 12. The LCM works in the same way: lcm(48, 36) = 144, then lcm(144, 120) = 720. GCF and HCF are other names for the GCD.

</details>

<details>
<summary>How is a^b mod m calculated without a huge number?</summary>

By repeated squaring. The base is squared once for every binary digit of the exponent, and the squares at the digits that are 1 are multiplied. After every multiplication only the remainder modulo m is kept. An exponent of 100 digits takes about 330 squarings.

</details>

<details>
<summary>Why does my number have no inverse?</summary>

Because it shares a divisor with the modulus. Every multiple of 3 is 0 or 3 modulo 6, so no multiple is 1, and 3 has no inverse modulo 6. If the modulus is a prime number, every number has an inverse except its multiples.

</details>

<details>
<summary>Why does another tool show different Bézout coefficients?</summary>

There are infinitely many pairs. For 240 and 46, both x = -9, y = 47 and x = 14, y = -73 give 2. You get from one pair to the next by adding b ÷ gcd to x and subtracting a ÷ gcd from y.

</details>

<details>
<summary>How do I calculate an RSA private exponent?</summary>

Choose the inverse, with the public exponent as a and φ(n) or λ(n) as the modulus. In the example of the original RSA paper, the primes are 47 and 59, so φ(n) = 46 × 58 = 2668. The public exponent is 17, and its inverse modulo 2668 is the private exponent 157. Use this for exercises, not for real keys.

</details>
