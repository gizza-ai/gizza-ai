## About this tool

**Descriptive statistics** summarises a list of numbers with the measures you'd
reach for in a stats class or a quick data check:

- **Centre:** mean, median, mode (the most frequent value(s) — or none if all are
  unique)
- **Spread:** variance and standard deviation — both **population** (÷N) and
  **sample** (÷N−1) — plus range and the **interquartile range (IQR)**
- **Position:** min, max, first quartile (Q1) and third quartile (Q3)
- **Totals:** count and sum

Enter the numbers separated by spaces, commas, semicolons, or newlines. Write
them without thousands separators and with a decimal point: `45000` and `1.5`,
not `45,000` or `1,5`. Quartiles use the common linear-interpolation method (the
numpy default).

### Privacy

Everything runs **in your browser** via WebAssembly — your data is never uploaded.
Also available from the [gizza CLI](/) and in chat (which return the values as
structured JSON).

## FAQ

<details>
<summary>Why do I get two different standard deviations?</summary>

The tool reports both conventions: **population** standard deviation divides by
N (use it when your numbers are the whole population) and **sample** standard
deviation divides by N−1 (use it when they're a sample of something larger).
With a single number the sample figures are undefined: this page shows *n/a*,
and the JSON from the CLI and chat leaves them out.

</details>

<details>
<summary>My quartiles don't match Excel — which method is used?</summary>

Q1, the median and Q3 use **linear interpolation** on the sorted data — the
same method as numpy's default `percentile`. Excel's `QUARTILE.INC` matches
it, but `QUARTILE.EXC` and some textbooks use different conventions, so small
differences on short lists are expected and not a bug.

</details>

<details>
<summary>What does "mode: none" mean, and can there be several modes?</summary>

If no value appears more than once there is no mode, so the tool says *none*
rather than picking one arbitrarily. When several values tie for the highest
frequency, all of them are listed (a multimodal dataset). In the JSON from the
CLI and chat, no mode is an empty list.

</details>

<details>
<summary>Why does it say a number "could be one number or several"?</summary>

A comma separates values here, so `45,000, 52,000` could mean two salaries or
the four values 45, 0, 52 and 0. The tool asks instead of guessing. Remove the
thousands separators (`45000, 52000`), or put a space after every comma if they
really are separate values. If the whole input is one unbroken run such as
`120,135,128`, it is read as a list of three values.

</details>

<details>
<summary>How precise are the results?</summary>

Inputs are read as 64-bit floating point (about 15 significant digits),
calculated exactly, and each result is rounded once, to **6 decimal places**.
Results below 0.1 keep 6 significant digits instead, so a small variance does
not turn into 0, and numbers that lie very close together get more decimals.
`NaN`, `inf` or stray text produce an error naming the offending token rather
than a silent skip, and so does a result too large or too small to represent.

</details>
