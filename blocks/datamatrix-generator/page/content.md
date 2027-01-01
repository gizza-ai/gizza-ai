## Example

Type `SN-2024-00042` and leave the other fields as they are. You get a 16x16 symbol and this report:

```
Data Matrix ECC 200, 16x16 modules (rows x columns)
Content: text, 13 characters, 13 bytes; ASCII characters only, the same in every charset
Encodation: ASCII (9 codewords)
Capacity: 9 of 12 data codewords used, 3 left: room for at least 6 more digits or 3 more ASCII characters
Image: SVG, 200 x 200 pixels (width x height), 10 per module, quiet zone 2 modules
```

For GS1, choose "GS1 DataMatrix" and type `(01)09521234543213(17)261231(10)ABC123(21)SN42`. The report then shows what is in the symbol, with the separator where a scanner needs it:

```
GS1 DataMatrix ECC 200, 22x22 modules (rows x columns)
Content: GS1, 4 elements: (01) 09521234543213, (17) 261231, (10) ABC123, (21) SN42
Written as: <FNC1>01095212345432131726123110ABC123<FNC1>21SN42
Encodation: ASCII (24 codewords)
Capacity: 24 of 30 data codewords used, 6 left: room for at least 12 more digits or 6 more ASCII characters
Image: SVG, 260 x 260 pixels (width x height), 10 per module, quiet zone 2 modules
```

## What you can enter

| You have | Read the data as | What is written |
|---|---|---|
| Text, a serial number, a URL | Text | Every character, also spaces and line breaks |
| GS1 element strings in brackets | GS1 DataMatrix | FNC1, then identifiers and values without the brackets |
| Bytes or control characters | Hex bytes | The bytes as they are |

- **One symbol at a time.** Several lines go into one symbol, with their line breaks.
- **Data that starts like GS1**, such as `(01)09521234543213`, is refused until you choose GS1 or "Text, exactly as typed". A symbol with the brackets as text looks the same but fails in a GS1 system.
- **`\n`, `\x1D` and `<GS>` are not control characters here.** They are encoded as you see them, with a note. Use hex for control characters and GS1 for FNC1.

## Characters outside ASCII

Plain letters, digits and signs are the same in every charset. For others, the scanner must know the charset, and not every scanner gets it right.

| Setting | Written as | Use it when |
|---|---|---|
| Latin-1 if possible, else UTF-8 with ECI | Latin-1 for é, ü, ß and °. UTF-8 with ECI 26 for €, 漢 and emoji | You do not know the scanner |
| Latin-1 only | Latin-1, or an error | The scanner follows the standard |
| UTF-8 with ECI | UTF-8, with a mark that says so | The scanner supports ECI |
| UTF-8 without ECI | UTF-8 bytes only | The software behind the scanner expects UTF-8 |

The report says what was written. Test one label with your own scanner before you print a thousand.

## Sizes and capacity

The smallest size that fits is chosen for you, or you pick one. Sizes are rows x columns, so 8x18 is a flat rectangle. If the data does not fit in the size you picked, the error names the size it needs.

| Size | Digits | Letters | Bytes |
|---|---|---|---|
| 10x10 | 6 | 3 | 1 |
| 12x12 | 10 | 6 | 3 |
| 16x16 | 24 | 16 | 10 |
| 20x20 | 44 | 31 | 20 |
| 26x26 | 88 | 64 | 42 |
| 32x32 | 124 | 91 | 60 |
| 52x52 | 408 | 304 | 202 |
| 104x104 | 1,632 | 1,222 | 814 |
| 132x132 | 2,608 | 1,954 | 1,302 |
| 144x144 | 3,116 | 2,335 | 1,556 |
| 8x18 | 10 | 6 | 3 |
| 8x32 | 20 | 13 | 8 |
| 12x26 | 32 | 22 | 14 |
| 12x36 | 44 | 31 | 20 |
| 16x36 | 64 | 46 | 30 |
| 16x48 | 98 | 72 | 47 |

"Letters" are letters of one case, with digits and spaces. Mixed case and punctuation take more room. The report shows how many data codewords are used and how much more fits without a larger symbol.

## Printing

- **Module size:** use at least 4 to 5 printer dots per module. At 300 dpi, 5 dots are 0.42 mm. An SVG can be scaled freely; a PNG should be printed without scaling.
- **Width on the label:** (columns + 2 x quiet zone) x module width. A 16x16 symbol with a quiet zone of 2 and modules of 0.5 mm is 10 mm wide.
- **Quiet zone:** the standard requires at least 1 empty module on all sides. The default is 2, and 0 to 10 are possible.
- **Colours:** dark modules on a light background. Light modules on a dark background are allowed, but not every scanner reads them.

## Limits

- One image has modules of 1 to 40 pixels.
- GS1: identifiers, lengths, characters, check digits and dates are checked. Which identifiers must be used together is not checked.
- 144x144 exists in two forms, because encoders disagree on the order of its error correction. This tool follows ISO/IEC 16022. Some scanners expect the other form, so stay at 132x132 if you can.
- Not available: the longer DMRE rectangles of ISO/IEC 21471, structured append and the old types ECC 000 to 140.

## FAQ

<details>
<summary>What is the difference between Data Matrix and GS1 DataMatrix?</summary>

The symbol is the same. A GS1 DataMatrix starts with the special character FNC1, and its content is a list of Application Identifiers and values, such as `01` for the product number (GTIN). Scanners report FNC1, so that software knows how to read the rest.

</details>

<details>
<summary>Why does the tool refuse my GTIN with 13 digits?</summary>

Application Identifier (01) always takes 14 digits. Write a GTIN-13 with a zero in front: `9521234543213` becomes `(01)09521234543213`. The check digit stays the same.

</details>

<details>
<summary>How do I put a bracket inside a GS1 value?</summary>

Write a backslash before it: `(10)LOT\(A\)7` is the batch number `LOT(A)7`. Without the backslash, a bracket starts the next Application Identifier.

</details>

<details>
<summary>How much damage can a symbol take?</summary>

Every size has a fixed amount of Reed-Solomon error correction, so there is no level to choose, unlike in a QR code. A 16x16 symbol has 12 data and 12 error correction codewords and can repair 6 wrong codewords.

</details>

<details>
<summary>Why does my phone not read the symbol?</summary>

Many camera apps only read QR codes. Try an app that lists Data Matrix. If the symbol is read but shows wrong characters, change the charset.

</details>

<details>
<summary>What are ASCII, C40, Text, X12, EDIFACT and Base 256 in the report?</summary>

They are the ways in which a Data Matrix packs data. ASCII puts two digits in one codeword, C40 and Text put three letters in two, and Base 256 stores bytes. The tool picks the combination that needs the fewest codewords. Every scanner reads all of them.

</details>
