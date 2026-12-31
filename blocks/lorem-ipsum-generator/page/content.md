## What it does

Choose a number and a unit, and you get that much placeholder text. The number is always exact. Below the text are its real counts.

For example, 10 words give:

```
Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do.
```

1 paragraph, 1 sentence, 10 words, 64 characters (55 without spaces)

| Unit | What you get | Most per request |
| --- | --- | --- |
| Paragraphs | 4 to 7 sentences each | 200 |
| Sentences | 6 to 14 words each, in one paragraph | 1000 |
| Words | Exactly that many, in one paragraph. The last sentence is shortened if needed. | 10000 |
| Characters | Exactly that many, in one paragraph, from 2 up. The text ends with a whole word and a full stop. | 100000 |

The sentences of the standard passage have up to 19 words.

## How the text begins

- **Standard passage** gives the whole classic text first, from "Lorem ipsum dolor sit amet" to "id est laborum." (69 words, 4 sentences). Random text follows. If you ask for less, you get the first part of it.
- **Opening only** gives "Lorem ipsum dolor sit amet, consectetur adipiscing elit." and then random text.
- **Random text** has no classic part.

The random text uses the words of the passage and of the two sections by Cicero that it comes from. It has no meaning.

## The standard passage

> Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.

## FAQ

<details>
<summary>How do I get the same text again?</summary>

Use the same settings and the same seed. The seed is a whole number from 0 to 4294967295 that picks the random text, here and on the command line. For other text, press "New random text" or type another seed.

</details>

<details>
<summary>Why does a new seed not change my text?</summary>

The standard passage is always the same. One paragraph that begins with it has no random part. Set "Begin with" to random text, or ask for more.

</details>

<details>
<summary>What counts as a character?</summary>

Letters, full stops, commas and spaces, and the two line breaks between paragraphs. HTML tags are not counted. So 160 characters as HTML are 160 characters of text and 7 more for the `<p>` and `</p>`.

</details>

<details>
<summary>How can the number of characters be exact without cutting a word?</summary>

The last words are chosen by their length, so that the full stop is the last character. A note says when this was done. With fewer than 8 characters there may be no room to begin with "Lorem", and a note says that too.

</details>

<details>
<summary>What is the difference between plain text and Markdown?</summary>

None. Markdown separates paragraphs with a blank line, and so does the plain text here. HTML puts each paragraph in `<p>` and `</p>` on its own line.

</details>

<details>
<summary>What does lorem ipsum mean?</summary>

Nothing as it stands. It is a scrambled piece of "De finibus bonorum et malorum", which Cicero wrote in 45 BC. "Lorem" is the end of "dolorem", which means pain. Designers use it so that readers look at the layout and not at the words.

</details>
