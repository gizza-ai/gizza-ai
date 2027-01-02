## How to use it

1. Write each 18-hole round on its own line: **adjusted gross score**, **Course Rating**, **Slope Rating**. For example `85 71.2 131`. Both ratings are on the scorecard, for the tees you played.
2. If you know the **PCC** (playing conditions calculation) of that day, add it as a fourth number: `95 69.8 120 1`. Without it, 0 is used.
3. If you already have **differentials**, for example from an app, enter them in the second field: `11.9, 14.2, 9.8`. You can use one field or both; together they are added up, so enter each round only once.
4. With more than 20 rounds, choose whether the oldest or the newest round comes first. Only the latest 20 count.

You can also paste a table. Put the headings on the first line: `Score`, `Course Rating`, `Slope Rating`, `Rating/Slope` and `PCC`, in any order. Columns `Date`, `Course`, `Tees`, `Par`, `Differential` and `#` are skipped. `Score 85, CR 71.2, Slope 131` works without headings, and so does a list with the numbers `1.`, `2.`, `3.` in front. A Markdown table with `|` between the cells works too. In the second field you can paste a table with `Date` and `Differential`.

## Example

Three rounds: 85 on a course with rating 71.2 and slope 131, 90 on 70.1 and 125, and 88 on 71.0 and 120.

- (113 ÷ 131) × (85 − 71.2) = 11.90, so **11.9**
- (113 ÷ 125) × (90 − 70.1) = 17.99, so **18.0**
- (113 ÷ 120) × (88 − 71) = 16.01, so **16.0**

With three rounds the lowest differential counts, minus 2.0: 11.9 − 2.0 = **9.9**.

## How many rounds count

| Rounds | Differentials that count | Adjustment |
| --- | --- | --- |
| 3 | lowest 1 | −2.0 |
| 4 | lowest 1 | −1.0 |
| 5 | lowest 1 | none |
| 6 | lowest 2 | −1.0 |
| 7 or 8 | lowest 2 | none |
| 9 to 11 | lowest 3 | none |
| 12 to 14 | lowest 4 | none |
| 15 or 16 | lowest 5 | none |
| 17 or 18 | lowest 6 | none |
| 19 | lowest 7 | none |
| 20 | lowest 8 | none |

This is the table of Rule 5.2 in the Rules of Handicapping of the USGA and The R&A. The average of the differentials that count, plus the adjustment, is rounded to the nearest tenth.

## Limits

- The result is an estimate, not an official Handicap Index. It leaves out the soft and hard caps, exceptional score reductions and committee adjustments. Only a golf club or association can issue an official index.
- Only 18-hole rounds. 9-hole scores are not supported, and there is no Course or Playing Handicap.
- Score 40 to 200, Course Rating 40 to 90 with at most one decimal, Slope Rating 55 to 155, PCC −1 to 3. A score more than 20 below the Course Rating is refused.
- With 1 or 2 rounds you see the differentials, but no index. The highest index is 54.0.
- Values that do not fit as score, rating, slope, such as `85 131 71.2`, are refused. Put headings above them if your order is different. A pair with a slash, `71.2/131`, is always rating and slope, and goes behind the score.
- Some lists without headings also fit in another order. They are read as score, rating, slope, with a note. This is about whole numbers, such as `85 72 70` or `113 72 85`, and about lists in which every score is higher than its slope, such as `131 71.2 85`. There is no note if another round in the list rules the other order out, or if a rating and slope in it has a slash.
- A remark behind a value, `(home course)` or `# home course`, is skipped with a note. One with a digit, or with a word such as holes, nine, not or net, is refused, because it can change what the numbers mean.
- Without headings, write a Course Rating above 80 with its decimal, as `81.0`. A whole number there looks like a score.
- Differentials from −20 to 100. More than one decimal is first rounded to the nearest tenth. Write a round below the Course Rating as `-1.2`; `+1.2` is refused because it can mean both.
- `11,9 14,2 9,8` is read with decimal commas. `11,14,9` is refused, because the comma could be either; put a space after it. `10,5 12.3 9.8` is refused for the same reason.
- At most 200 rounds and 20,000 characters per field. If you use both fields, at most 20 together, and the same differentials in both are refused.

## Questions

<details>
<summary>What is an adjusted gross score?</summary>

Your strokes with a maximum for each hole. Once you have a Handicap Index, the maximum is net double bogey: par + 2, plus the handicap strokes you receive on that hole. Before your first index it is par + 5. If you enter your plain gross score and had a very bad hole, the index can come out too high.

</details>

<details>
<summary>Why is my handicap lower than my average score suggests?</summary>

Only your best rounds count: with 20 rounds, the lowest 8. The index shows what you can do on a good day, not what you usually score.

</details>

<details>
<summary>What does +1.2 mean?</summary>

It is a plus handicap, better than scratch. The calculated value is −1.2, and the player gives strokes back to the course. A player with 1.2, without the plus, receives strokes.

</details>

<details>
<summary>How are differentials rounded?</summary>

To the nearest tenth, with .05 upwards. That also holds below zero, so −1.55 becomes −1.5 and not −1.6.

</details>

<details>
<summary>Why does my app or club show another index?</summary>

It may have limited a rise with the soft or hard cap, reduced the index after an exceptional score, combined 9-hole rounds, or used a PCC that you did not enter. It also uses your adjusted gross scores, which can be lower than the scores on your card.

</details>

<details>
<summary>Where do I find the PCC?</summary>

It is calculated each day from the scores handed in on that course, and it is listed with the round in your scoring record. It is −1, 0, 1, 2 or 3, and most days it is 0.

</details>
