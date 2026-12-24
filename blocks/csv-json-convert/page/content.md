## CSV ⇄ JSON converter

Paste CSV or JSON and convert it to the other format — both directions, right in
your browser. Nothing is uploaded: the conversion runs locally in WebAssembly, so
your data never leaves your device.

### How it works

- **Direction** — leave it on **auto** and the tool detects the input (text that
  starts with `[` or `{` is treated as JSON and converted to CSV; anything else is
  parsed as CSV and converted to JSON). Force a direction if you need to.
- **CSV → JSON** — with *first row is headers* on (the default) you get an array
  of objects keyed by the header names; turn it off to get an array of arrays.
  Numbers (`30`, `5.00`, `-3.2`, `.5`, `1.5e3`), `true`/`false`, and empty cells
  become JSON numbers, booleans, and `null`. A number keeps its value, not its
  spelling: `5.00` becomes `5.0`. Leading zeros (`007`) and a leading `+` stay
  strings, so zip codes and phone numbers are preserved.
- **Uneven CSV** — a repeated header gets a suffix (`a,a` becomes `a` and `a_2`),
  a short row is filled up with `null`, and cells beyond the header go under a
  blank key (`""`, then `_2`, `_3`). Blank lines are skipped. A quoted cell that is
  never closed is an error.
- **JSON → CSV** — pass an array of objects (the column order is the union of all
  keys, in first-seen order) or an array of arrays (short rows get blank cells).
  Nested objects and arrays are
  written as compact JSON in the cell so nothing is dropped — or turn on
  **flatten** to expand them into dot-notation columns instead (`{"addr":{"city":
  "NYC"}}` becomes an `addr.city` column). If two keys would flatten to the same
  column name, you get an error instead of a lost value.
- **Delimiter** — use any single ASCII character except a double quote or line
  break, or the words `tab`, `comma`, `semicolon`, or `pipe`. Quoted fields and embedded commas/newlines are handled
  per RFC 4180.
- **Size** — results over 256 MB are refused (about 12 MB in the command-line tool
  and chat). JSON where every row has different keys grows fastest, because each
  key becomes a column.

### Examples

`name,age` / `Alice,30` → `[{"name":"Alice","age":30}]`

`[{"a":1,"b":2},{"a":3,"c":4}]` → a CSV with columns `a,b,c` and blank cells where
a row is missing a key.

### FAQ

<details>
<summary>Is my data uploaded anywhere?</summary>

No. The converter is compiled to WebAssembly
and runs entirely in your browser tab.

</details>

<details>
<summary>Does it support TSV?</summary>

Yes — set the delimiter to `tab`.

</details>

<details>
<summary>Why did my number stay a string?</summary>

Only plain numbers are converted. These stay text:

- leading zeros or a leading `+` (`007`, `+1`), so codes and phone numbers survive
- whole numbers too long for a 64-bit integer (about 19 digits), usually IDs
- a whole number with a bare exponent (`1E5`, `12e3`), because product codes look
  like that. `1.5e3` and `1E+05` are numbers.
- numbers with a space, thousands separator, currency or percent sign (` 2`,
  `1,000`, `$5`, `5%`). A space after the comma belongs to the cell, and to the
  header name too: `a, b` gives the key `" b"`.

</details>

<details>
<summary>What about TRUE, null, and quoted numbers?</summary>

Only lowercase `true` and `false` become booleans; `TRUE` and `False`, as Excel
exports them, stay text. The word `null` also stays text: only an empty cell
becomes `null`. Quotes in CSV do not mark text, so a quoted `"123"` still becomes
the number 123.

</details>

<details>
<summary>My CSV starts with a bracket and I get a JSON error. Why?</summary>

On **auto**, text starting with `[` or `{` is read as JSON. Set the direction to
**csv-to-json**.

</details>
