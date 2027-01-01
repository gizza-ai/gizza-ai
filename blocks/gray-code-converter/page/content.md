## Examples

| Values | Direction | Result |
|---|---|---|
| `0110` | Binary to Gray | Binary 0110 is Gray `0101` |
| `0101` | Gray to binary | Gray 0101 is binary `0110`, decimal 6 |
| `5` | Binary to Gray | Binary 101 is Gray `111` |
| `0x1F` | Binary to Gray | Binary 00011111 is Gray `00010000` |

Each result shows the ordinary number in binary, decimal and hex, and next to it the Gray code. "Gray as decimal" and "Gray as hex" are the Gray bits read as if they were an ordinary number, which is how they often appear in software.

## Gray code table for 0 to 15

In Gray code, each step changes only one bit. From 7 to 8, binary changes four bits (0111 to 1000), but Gray code one (0100 to 1100).

| Decimal | Binary | Gray code | Decimal | Binary | Gray code |
|---|---|---|---|---|---|
| 0 | 0000 | 0000 | 8 | 1000 | 1100 |
| 1 | 0001 | 0001 | 9 | 1001 | 1101 |
| 2 | 0010 | 0011 | 10 | 1010 | 1111 |
| 3 | 0011 | 0010 | 11 | 1011 | 1110 |
| 4 | 0100 | 0110 | 12 | 1100 | 1010 |
| 5 | 0101 | 0111 | 13 | 1101 | 1011 |
| 6 | 0110 | 0101 | 14 | 1110 | 1001 |
| 7 | 0111 | 0100 | 15 | 1111 | 1000 |

For other widths, choose the sequence and a width from 1 to 12 bits.

## How it is calculated

- **Binary to Gray:** XOR the number with itself shifted right by one bit. `0110 XOR 0011 = 0101`. In code: `n ^ (n >> 1)`.
- **Gray to binary:** keep the first bit. Each next binary bit is the binary bit before it XOR the Gray bit at its own place. This is the same as an XOR of all shifted copies: `0101 XOR 0010 XOR 0001 = 0110`.

## What you can enter

- **One value or a list** with commas, semicolons or line breaks, in binary, decimal or hex. The prefixes `0b` and `0x` work, and so do underscores, as in `1010_0101`.
- **Leading zeros** in binary and hex set the width: `0110` has 4 bits and `0x06` has 8. Decimal numbers in a list all get the width of the largest one. Enter a width to get more leading zeros.

### If something can be read in two ways

- **101** is read as binary on Auto, with a note. Choose decimal for one hundred and one. If a value in the list has a digit from 2 to 9, all values without a prefix are decimal; if one has letters, they are hex.
- **Binary or already Gray?** That cannot be seen from the digits. The direction decides, and the result says which was used.
- **1,500** is an error, because it can be one number or two. Write `1500`, or `1, 500` with a space.
- **1011 0110** is an error. Write `1011_0110` for one value, or use a comma for two.
- **0110b**, **1e3** and **10** next to `0x1F` are errors on Auto. Use a prefix or choose the base.

## Limits

- Values of up to 64 bits (18446744073709551615), at most 500 values and 50,000 characters.
- A sequence has at most 12 bits, which gives 4096 codes.
- No negative numbers, fractions or ranges such as `0-7`. For a two's complement number, enter its bits.
- Only the reflected binary Gray code, the usual one. Balanced and other Gray codes are not supported.

## FAQ

<details>
<summary>How do I know if my value is binary or Gray code?</summary>

The digits alone do not tell. Look at the source: absolute rotary encoders often send Gray code, and their data sheet says so. In a series of readings from a slow movement, Gray code changes one bit at a time.

</details>

<details>
<summary>Is Gray code 1110 the number 14?</summary>

No, it stands for 11. Read as ordinary binary, 1110 would be 14, but Gray code has its own order. Choose Gray to binary to get the number.

</details>

<details>
<summary>Why are leading zeros kept?</summary>

A Gray code belongs to a fixed number of bits, such as the tracks of an encoder. More leading zeros do not change the value, but the code has to have the width that your device expects.

</details>

<details>
<summary>Does the Gray code sequence wrap around?</summary>

Yes, for the full sequence. The last code also differs from the first in one bit: with 4 bits, 1000 and 0000. If you use only part of the sequence, such as 0 to 9, that is no longer true.

</details>

<details>
<summary>Can I use it for a Karnaugh map?</summary>

Yes. The rows and columns of a Karnaugh map are in Gray code order. For two variables, list the sequence for 2 bits: 00, 01, 11, 10.

</details>
