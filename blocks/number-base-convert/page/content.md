## About this tool

This converter writes a number in another base (radix): binary (2), octal (8), decimal (10), hexadecimal (16) or any other base from 2 to 36. Whole numbers of any size are exact, not only those that fit in 64 bits. Letters are the digits after 9: A is 10, F is 15 and Z is 35. Upper and lower case mean the same.

### Worked example

`255` gives these results:

| Base | Result | Check |
| --- | --- | --- |
| Binary (2) | 11111111 | 128 + 64 + 32 + 16 + 8 + 4 + 2 + 1 |
| Octal (8) | 377 | 3 × 64 + 7 × 8 + 7 |
| Decimal (10) | 255 | |
| Hexadecimal (16) | FF | 15 × 16 + 15 |

Tick **Show the steps** for the written method: place values to get to decimal, repeated division for the whole part, and repeated multiplication for the fraction. Steps are shown for numbers of at most 40 digits with a whole part below 2^64, with at most 16 lines for a fraction.

### Which base is the number in?

With **Auto**, `0x` in front means hexadecimal, `0b` binary and `0o` octal. Everything else is read as decimal, so `1010` is one thousand and ten, and `FF` is an error. If you know the base, choose it. The result always says how the number was read.

### Fractions

Many fractions that end in one base repeat forever in another. `0.1` in binary is `0.0(0011)`: the digits in parentheses repeat. The exact form is shown if the digits before and in the first repetition are at most 200. Below it are the plain digits, up to the number you choose (32 at first, at most 1000). They are cut off, not rounded, and a note says so.

You can enter repeating digits too: `0.(3)` is one third, which is `0.1` in base 3.

### Two's complement

Negative numbers get a minus sign: -5 is `-101` in binary. Computers mostly store them as two's complement instead, which depends on the number of bits. So choose the direction and enter the bits, from 2 to 1024:

- **Number to bit pattern:** -5 in 8 bits is `11111011`, or `FB` in hexadecimal. The number must fit: -128 to 127 for 8 bits.
- **Bit pattern to number:** `11111011` in 8 bits is -5. A shorter pattern is filled with zeros in front.

### What you can type

- One number of at most 10,000 characters, with a point before the fraction.
- Single spaces or `_` between groups of digits, as in `1111 0000` or `1 234 567`. With spaces, the groups must have the same length, and three digits in decimal.
- `1,234,567` is accepted, but `1,500` is refused, because it could be 1500 or 1.5.
- Scientific notation such as `1e5`, calculations and lists are refused.

## FAQ

<details>
<summary>How do I convert binary to decimal by hand?</summary>

Multiply each digit by its power of 2 and add. `101101` is 32 + 8 + 4 + 1 = 45. The same works for every base: in hexadecimal the places are 1, 16, 256 and so on.

</details>

<details>
<summary>How do I convert decimal to binary by hand?</summary>

Divide by 2 again and again and write down the remainders. Read from the last remainder to the first. For 6: 6 ÷ 2 = 3 remainder 0, 3 ÷ 2 = 1 remainder 1, 1 ÷ 2 = 0 remainder 1, so 110.

</details>

<details>
<summary>Why is 0.1 not exact in binary?</summary>

A fraction ends in binary only if its denominator, in lowest terms, is a power of 2. 0.1 is 1/10, and 10 has the factor 5. So the digits 0011 repeat forever, and computers store a rounded value.

</details>

<details>
<summary>Is 0xFF equal to 255 or -1?</summary>

As a plain number it is 255. As an 8-bit two's complement pattern it is -1, and in 16 bits it is 255 again. That is why this tool only uses two's complement if you choose it and enter the bits.

</details>

<details>
<summary>Why do the bases stop at 36?</summary>

Ten digits and 26 letters give 36 symbols. Larger bases need an extra convention, and there are several. Base58, Base62 and Base64 are mostly used to encode data, each with its own alphabet, and need a separate tool.

</details>

<details>
<summary>Are my numbers uploaded?</summary>

No. The page calculates in your browser and sends your numbers nowhere.

</details>
