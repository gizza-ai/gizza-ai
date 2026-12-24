## Examples

| You enter | Format | Hex | Exact value |
|---|---|---|---|
| `0.1` | float32 | 0x3DCCCCCD | 0.100000001490116119384765625 |
| `0.1` | float64 | 0x3FB999999999999A | 0.1000000000000000055511151231257827021181583404541015625 |
| `-118.625` | float32 | 0xC2ED4000 | -118.625 |
| `0x40490FDB` | float32 | 0x40490FDB | 3.1415927410125732421875 |
| `0x7F800000` | float32 | 0x7F800000 | Infinity |

You also get the sign, exponent and mantissa bits, the rounding error, the shortest decimal, the hex float, the floats next below and above, and the bytes in little-endian order.

## How a float is stored

| Format | Sign | Exponent | Mantissa | Bias |
|---|---|---|---|---|
| float32 (single, C `float`) | 1 bit | 8 bits | 23 bits | 127 |
| float64 (double, C `double`, JavaScript, Python) | 1 bit | 11 bits | 52 bits | 1023 |

- **Normal:** (-1)^sign × 2^(exponent - bias) × 1.mantissa. The 1 in front is not stored.
- **Subnormal and zero (exponent bits all 0):** (-1)^sign × 2^(1 - bias) × 0.mantissa
- **Exponent bits all 1:** infinity if the mantissa is 0, otherwise NaN

**Worked example:** -118.625 as float32. It is negative, so the sign is 1. In binary 118.625 is 1110110.101, which is 1.110110101 × 2^6. The exponent field is 6 + 127 = 133 = `10000101`. The mantissa is what follows the point, `11011010100000000000000`. Together that is 0xC2ED4000.

## What you can enter

- **A number:** `0.1`, `-118.625`, `1e-3`, `-0`, `inf`, `nan`, or a hex float such as `0x1.8p+1`. With `f` after a dot or exponent, as in `0.1f`, only float32 is shown.
- **Hex bits:** all 8 or 16 digits, such as `0x40490FDB`, or bytes such as `DB 0F 49 40`. `0x40490FDB` is always read as bits, not as the integer 1078530011.
- **Binary bits:** all 32 or 64 digits, with or without spaces and `0b`.
- **Always write 0x for hex.** Without it, digits that could also be a number are refused. `16777217` could be a number or 8 hex digits, so write `16777217.0` or `0x16777217`.
- **32 or 64 digits that are all 0 or 1** are read as bits, and a note says so.
- **Commas:** `1,500` is refused, because it could be 1500 or 1.5. `0,1` is read as 0.1, and a note says so. A dot is the decimal mark.
- **Byte order:** for bytes copied from a PC's memory or a little-endian file, choose little-endian. Separate bytes read as big-endian get a note with the other value. Little-endian with a number is refused.

## Limits

- float32 and float64 only. No 16-bit, bfloat16, 80-bit or 128-bit floats.
- One value at a time, at most 1200 characters. Two groups of 8 hex digits are refused unless you choose float64, because they could be two float32 values.
- Short bit patterns are refused, not filled with zeros: write `0x00000001`, not `0x1`.
- Bits are not converted to the other format, so 8 hex digits with float64 is an error. To convert, enter the exact value as a number.
- No fractions, calculations or spaces in a number.
- Numbers are rounded to the nearest float, and to the even one in a tie. Other rounding modes are not available.
- The rounding error is shown with 4 significant digits.

## FAQ

<details>
<summary>Why is 0.1 not stored exactly?</summary>

A float is a whole number times a power of two, and 0.1 cannot be written that way, just as 1/3 has no end in decimal. The nearest float32 is 0.100000001490116119384765625. That is why 0.1 + 0.2 is not exactly 0.3 in most programming languages.

</details>

<details>
<summary>What is the difference between the exact value and the shortest decimal?</summary>

The exact value has every digit of what is stored. The shortest decimal has only as many digits as needed to get the same bits back, and is what many languages print. For 0x3DCCCCCD the shortest decimal is 0.1.

</details>

<details>
<summary>Why do my hex bytes give a strange value?</summary>

They are probably in the other byte order. A PC stores the float32 0x40490FDB as the bytes DB 0F 49 40. Set the byte order to little-endian to read them.

</details>

<details>
<summary>What is a subnormal number?</summary>

A number so small that the exponent bits are all 0. It has no hidden 1, so it has fewer significant bits. For float32 these are the values above 0 and below about 1.18e-38, for float64 below about 2.23e-308.

</details>

<details>
<summary>What is the difference between a quiet and a signaling NaN?</summary>

The first mantissa bit: 1 is quiet and 0 is signaling, as on x86 and ARM processors. A signaling NaN is meant to raise an exception when it is used. Some old processors used the bit the other way round.

</details>

<details>
<summary>Why is 16777217 different as a float32?</summary>

A float32 has 24 significant bits, so above 16777216 it can no longer hold every whole number. 16777217 is stored as 16777216. For float64 the same happens above 9007199254740992.

</details>
