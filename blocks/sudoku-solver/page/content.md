## Example

This puzzle, typed into the grid or pasted as text:

```
53..7....
6..195...
.98....6.
8...6...3
4..8.3..1
7...2...6
.6....28.
...419..5
....8..79
```

gives this solution, the only one it has:

```
5 3 4 | 6 7 8 | 9 1 2
6 7 2 | 1 9 5 | 3 4 8
1 9 8 | 3 4 2 | 5 6 7
------+-------+------
8 5 9 | 7 6 1 | 4 2 3
4 2 6 | 8 5 3 | 7 9 1
7 1 3 | 9 2 4 | 8 5 6
------+-------+------
9 6 1 | 5 3 7 | 2 8 4
2 8 7 | 4 1 9 | 6 3 5
3 4 5 | 2 8 6 | 1 7 9
```

## How to write a puzzle as text

- Give 81 cells, row by row from the top left, on one line or in 9 rows of 9.
- Use `1` to `9` for clues and `0` or `.` for empty cells. `_`, `*`, `?`, `x` and `-` also work.
- Spaces, commas, bars and border lines between cells are ignored.
- Cells copied from a spreadsheet can be blank, as long as each row has all 9 fields.
- A grid with a missing or extra cell gives an error that names the row. It is never padded.

## What the result can be

| Result | Meaning |
|---|---|
| Exactly one solution | A proper puzzle. The solution is certain. |
| Several solutions | There is no single answer. You see how many there are (counted up to 100) and two examples. |
| The clues break the rules | A digit is repeated in a row, column or box. The cells are listed. |
| No solution | Usually one digit is wrong. If leaving out one digit would fix the puzzle, that digit is named where possible. |

## Steps and hints

The steps use the simplest technique that helps: last empty cell, hidden single, naked single, locked candidates, naked and hidden pairs, naked and hidden triples, and X-Wing. Very hard puzzles need more than that. The remaining cells are then found by search, and the steps say so.

A hint shows only the next digit and why it goes there.

## Limits

- Classic 9x9 Sudoku only. Other sizes, and variants with extra rules such as diagonals or cages, are not supported.
- One puzzle at a time, at most 10,000 characters.

## FAQ

<details>
<summary>Can I check a Sudoku I have partly filled in?</summary>

Yes. Enter the clues together with your own digits. If you get a solution, everything so far is right. If one of your digits is wrong, you see that the grid has no solution, or that a digit is repeated.

</details>

<details>
<summary>Why does my puzzle have more than one solution?</summary>

Most often a clue was left out. With fewer than 17 clues a Sudoku always has several solutions or none. That limit was proved by computer in 2012. If the puzzle has extra rules, such as diagonals, the solver does not know them and finds too many solutions.

</details>

<details>
<summary>What does r1c2 mean?</summary>

Row 1, column 2, counted from the top left. Boxes are numbered 1 to 9 from left to right, top to bottom, so box 5 is the one in the middle.

</details>

<details>
<summary>Is my puzzle sent to a server?</summary>

No. The solver runs in your browser.

</details>
