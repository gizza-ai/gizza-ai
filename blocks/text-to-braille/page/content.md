## Example

`Room 3b, 2nd floor` becomes:

⠠⠗⠕⠕⠍ ⠼⠉⠰⠃⠂ ⠼⠃⠝⠙ ⠋⠇⠕⠕⠗

Three of the signs are not letters. ⠠ makes the next letter a capital, ⠼ starts a number, and ⠰ says that the next sign is the letter b and not the digit 2. The list below the result explains each of these signs that your text needs.

## What it does

The tool follows the Rules of Unified English Braille (UEB), third edition 2024, the braille code of the English-speaking countries. It writes uncontracted braille, also called Grade 1: every letter is spelled out.

| Print | Braille | Rule |
|---|---|---|
| Hello | ⠠⠓⠑⠇⠇⠕ | one capital letter |
| NEW | ⠠⠠⠝⠑⠺ | a word in capitals |
| DO NOT ENTER | ⠠⠠⠠⠙⠕ ⠝⠕⠞ ⠑⠝⠞⠑⠗⠠⠄ | three or more words in capitals |
| 1,250.75 | ⠼⠁⠂⠃⠑⠚⠲⠛⠑ | one number sign for the whole number |
| café | ⠉⠁⠋⠘⠌⠑ | the accent comes before the letter |
| “Yes?” | ⠦⠠⠽⠑⠎⠦⠴ | opening and closing marks differ |

## Formats

- **Braille characters:** Unicode braille that you can paste into documents, messages and web pages. Blank cells are normal spaces.
- **BRF:** the same cells in North American Braille ASCII, the format that embossers and braille displays read. Set the number of cells per line, often 40, download the text and change the ending of the file to `.brf`. There are no page breaks in it.
- **Dot numbers:** `125-24` for "hi", useful with a slate and stylus, a Perkins brailler or a label maker.

## How unclear text is read

Print is followed as you typed it. When something has two meanings, a note says which one was used.

- A `-` is a hyphen, also between numbers. Type `−` for a minus sign and `×` instead of x for times.
- `1/2` keeps its slash. `½` becomes a braille fraction.
- `4 500 000` is three numbers. Write `4,500,000`, or use no-break spaces, for one number.
- `6"` is six inches, but a `"` that ends a quotation closes it.
- Three or more underscores in a row are one blank to fill in.

## Limits

- At most 20,000 characters at a time. Line breaks are kept, and several spaces become one.
- Letters A to Z with accents, Greek letters, digits, punctuation, currency and common math signs. Other scripts, such as Cyrillic, Chinese or Arabic, have their own braille codes and give an error. So does text that is already braille.
- An emoji or another symbol without a braille sign gets a placeholder and a note. A text can have 7 different ones, and 3 different accents without a sign.
- Lines can be 20 to 100 cells long. A longer word is divided with ⠐ at the end of the line.
- No Grade 2, no braille back to text, no music and no Nemeth math.

Have signs and labels for the public checked by a braille reader before they are made. Rules for public signs can ask for Grade 2, and for fewer capitals than the print has.

## FAQ

<details>
<summary>What is the difference between Grade 1 and Grade 2 braille?</summary>

Grade 1 writes every letter. Grade 2 has about 180 contractions, such as one cell for "the" or "and", so it is shorter and faster to read. Most English books use Grade 2. Grade 1 is common for beginners, short labels and names.

</details>

<details>
<summary>Why does the result have more cells than my text has letters?</summary>

Braille has no separate shapes for capitals and digits. The sign ⠠ marks a capital, and ⠼ turns the letters a to j into the digits 1 to 9 and 0. Many symbols, such as $ and %, take two cells. You can switch the capital signs off.

</details>

<details>
<summary>Can I print the Unicode braille on paper?</summary>

You can print it to look at, but flat ink cannot be felt. For braille that people can read you need an embosser, a slate, a brailler or raised dots in the right size. Choose BRF for an embosser.

</details>

<details>
<summary>Why do I see empty boxes instead of dots?</summary>

The font on your device has no braille characters. The text is still right, and it shows correctly on a device or in a font that has them. Dot numbers and BRF work with every font.

</details>

<details>
<summary>Can I use it for French, German or Spanish?</summary>

Single foreign words in an English text are fine. A whole text should use the braille code of its own language, where letters with accents often have one cell of their own. In French braille é is ⠿, while UEB writes ⠘⠌⠑.

</details>

<details>
<summary>Why does another translator give a slightly different result?</summary>

Some still use the older American code, in which for example the percent sign and parentheses differ. Others skip capital signs or close every quotation with the same mark. Two UEB translators can also differ where the rules leave a choice, such as in words with mixed capitals.

</details>
