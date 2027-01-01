## How to use it

Enter a domain name in either form, or a list with one name per line. A name with `xn--` is decoded to Unicode, and any other name is converted to ASCII. Choose a direction if you want the same form for all names.

| Input | Result |
|---|---|
| `bücher.de` | `xn--bcher-kva.de` |
| `xn--mnchen-3ya.de` | `münchen.de` |
| `例え.jp` | `xn--r8jz45g.jp` |
| `straße.de` | `xn--strae-oqa.de` |
| `https://bücher.de/a` | `https://xn--bcher-kva.de/a` |

### A worked example

`www.BÜCHER.de` has three labels, the parts between the dots. They are made lower case first. `www` and `de` are ASCII and stay as they are. `bücher` has an `ü`, so it is encoded: its ASCII letters `bcher`, a hyphen, and `kva`, which says that an `ü` goes in second place. With the prefix, the label is `xn--bcher-kva` and the name is `www.xn--bcher-kva.de`.

## What you can enter

- **Names:** one per line, or separated by commas or semicolons. Spaces separate names only if every part has a dot or starts with `xn--`; otherwise a space is an error.
- **URLs and e-mail addresses:** only the host is converted. The path and the part before the `@` stay as they are. Start a URL with `https://` if it has a `?` or `#` directly after the host. A comma after the slash of a URL belongs to the URL.
- **Raw Punycode:** in this mode, one string is converted by RFC 3492 without the `xn--` prefix, and no domain rules apply. Capitals are kept. A string that is all ASCII is decoded, unless you choose "To ASCII".

## What is checked

- **UTS 46, non-transitional.** These are the rules of current browsers. They decide whether a name is valid here, together with the length limits of the DNS: 63 bytes for a label and 253 for a name, in ASCII form.
- **Strict IDNA 2008.** Most registries follow these tighter rules. They allow no emoji, symbols or underscores, no hyphen at the start or end of a label, and none in positions 3 and 4. If a name breaks one, the result says which.
- **xn-- labels that are not genuine.** A label is refused if it does not decode, if it decodes to plain ASCII, or if its Unicode form is encoded in another way. Such labels can imitate another name.
- **Scripts.** You see the scripts in each label. If a label mixes them, such as Latin with a Cyrillic `а`, a note lists the characters. This is a fact, not a verdict: Japanese names mix scripts all the time.

## Limits

- At most 1,000 names, 10,000 labels and 200,000 characters.
- Raw mode: one string, with at most 2,000 characters to encode or 10,000 to decode.
- The character tables are those of Unicode 18.0. Older software may refuse characters that were added recently.
- It does not tell you whether a name is registered, or which characters a certain registry accepts.
- It does not look for lookalikes within one script, and does not convert the part of an e-mail address before the `@`.

## FAQ

<details>
<summary>Why do some tools turn straße.de into strasse.de?</summary>

They follow IDNA 2003, which replaced `ß` by `ss`. Newer rules keep the `ß`, so browsers go to `xn--strae-oqa.de`. These are two different names that can have two different owners. The Greek `ς` and the zero-width joiners have the same problem. If it matters for your name, a note shows both readings.

</details>

<details>
<summary>Can a domain name contain emoji?</summary>

Browsers accept many of them: `☕.us` is `xn--53h.us`. Strict IDNA 2008 does not allow symbols, so most registries refuse them, though a few register such names. Emoji that are joined from several parts, such as families, are refused by browsers too.

</details>

<details>
<summary>Are Punycode and xn-- the same?</summary>

Punycode is the method that writes Unicode text in ASCII: `bücher` becomes `bcher-kva`. Domain names add the prefix `xn--`, so that software knows the label is encoded. They are also made lower case and normalised first.

</details>

<details>
<summary>Why does my browser show xn-- instead of the real letters?</summary>

Browsers show the encoded form if a name could be mistaken for another one, for example if it mixes Latin and Cyrillic letters. Decode it here to see which characters it has.

</details>

<details>
<summary>Does it matter how the ü was typed?</summary>

No. An `ü` can be one character, or a `u` followed by a separate accent. Both are joined into one before encoding, so they give the same name.

</details>
