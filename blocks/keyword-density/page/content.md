## Example

The first example text above has 121 words and uses "standing desk" 6 times:

- Density: 6 ÷ 121 × 100 = 4.96%, above 3%, so it is rated as over-optimized.
- Share of all words: 6 × 2 ÷ 121 × 100 = 9.92%, because the phrase has two words.
- In range at this length: 1 to 3 uses.

## How it is calculated

density = uses of the keyword ÷ all words × 100

All words count, stop words included. A phrase counts as one use, which is how most density checkers do it. Some multiply by the number of words in the phrase; that number is shown as "Share of all words".

| Verdict | Meaning with the default range |
|---|---|
| Not found | the exact keyword is not in the text |
| Under-optimized | below 0.5% |
| Within | from 0.5% to 3%, both included |
| Over-optimized | above 3% |

The range of 0.5% to 3% is a rule of thumb of SEO tools. Google publishes no number. You can change both limits; they are in percent, so 0.03 means 0.03%. A single use is never rated as too many.

## What counts as a word or a use

- **Capitals** are ignored: `SEO` and `seo` are the same. For short keywords in capitals, such as `US`, a note says how many uses are written `us`.
- **Hyphens** separate words. `long-tail` is 2 words and the same as `long tail`.
- `don't`, `1,500`, `C++` and `C#` are 1 word each. After longer words, + and # are ignored, so `Disney+` is the same as `disney`, except in names such as `Notepad++`. With French or Italian stop words, `l'eau` is 2 words, but `aujourd'hui` is 1.
- **Exact words only.** Plurals, accents and spellings such as `ecommerce` for `e-commerce` are listed under "Other forms, not counted". Enter them as keywords of their own if you want to rate them.
- **Punctuation** ends a phrase: "running, shoes" is not a use of `running shoes`, and a note says how often that happens. So do empty lines, list items and new blocks in HTML. A single line break is read as a space, with a note.
- **Several keywords** (up to 10, with at most 10 words each and 1,000 characters in total) are separated by commas, semicolons or line breaks. Put a phrase with a comma in double quotes: `"New York, NY"`. In a list, a quotation mark without a partner is an error, except for inches as in `27"`.
- **Numbers with a comma** as keywords: `2024,2025` is read as 2 keywords, with a note. `1,500` is 1, and so is a number that is in the text as you typed it, such as `1,5`. Use semicolons to separate numbers such as `100;200`.
- **Web addresses** in the text are left out, with a note.

## HTML pages

Paste the source of the page. It is taken as HTML if it starts with an HTML tag, has a closing tag such as `</p>`, or has a `<br>` right after a word. A lone `<title>`, `<script>` or other tag whose content is left out does not make it HTML. You can also choose this yourself. As plain text, the letters of tags and of codes such as `&rarr;` count as words, and a note says so.

These do not count as words of the page:

- comments, alt texts and other attributes
- everything inside `script`, `style`, `title`, `textarea`, `iframe`, `noscript`, `noembed`, `noframes`, `template`, `canvas`, `video`, `audio`, `datalist`, `svg` and `math` elements, and `object` elements with a `data` attribute. If the closing tag of such an element is missing, the text after it can be lost, and a note says so.

For each keyword the result says whether it is in the title, the meta description and the H1.

Text that is hidden by CSS does count, and so do menus and footers. A note says how many words are in nav, footer and aside elements.

## The tables

They list the most used words and the phrases of 2 or more words, up to 5. Stop words such as "the" are left out, and so are phrases that start or end with one. By default a row needs at least 2 uses, and each table has up to 10 rows (at most 100).

## Limits

- At most 500,000 characters of text.
- Pages are not fetched. Open the page, copy its text or source, and paste it.
- Below 100 words a single use changes the density a lot, so the percentages say little. A note says so.
- Chinese, Japanese, Thai, Lao, Khmer and Burmese are written without spaces between words. Put spaces between them first.
- It counts words. It does not judge quality, synonyms or ranking.

## FAQ

<details>
<summary>What is a good keyword density?</summary>

There is no official number. Many SEO tools use a range such as 0.5% to 3%. Use it to notice a keyword that is missing or repeated too often, not as a target. If a sentence sounds unnatural when you read it aloud, change it, whatever the percentage.

</details>

<details>
<summary>Does Google punish a high keyword density?</summary>

Google's spam policies name keyword stuffing: repeating words or phrases so often that the text sounds unnatural. They do not give a percentage.

</details>

<details>
<summary>Why does another checker give a different number?</summary>

Checkers differ in what they count as a word (hyphens, numbers, menus), some leave stop words out of the total, and some multiply phrases by their length. Compare drafts with the same tool.

</details>

<details>
<summary>Why is my keyword not found although it is in the text?</summary>

Look at "Other forms, not counted" and at the notes. Usually the text has the plural, another spelling, or punctuation between the words.

</details>

<details>
<summary>Is my text uploaded?</summary>

No. On this page it is counted in your browser.

</details>
