## What you can enter

**An expression**, such as `A & !B | A & C`. The operators are:

| Operator | Words | Symbols |
|---|---|---|
| Not | `NOT` | `!` `~` `¬`, or `'` after a name: `A'` |
| And | `AND` | `&` `&&` `*` `.` `·` `∧` |
| Or | `OR` | <code>&#124;</code> <code>&#124;&#124;</code> `+` `∨` |
| Exclusive or | `XOR` | `^` `⊕` |
| Not and, not or | `NAND`, `NOR` | `↑`, `↓` |
| Equal | `XNOR` | `⊙` |
| Implies | `IMPLIES` | `->` `=>` |
| If and only if | `IFF` | `<->` `<=>` |

The constants are `0`, `1`, `true` and `false`. `T` and `F` are variables.

**Row numbers** of the truth table:

- `m(1, 3, 5)` or `Σm(1, 3, 5)`: the minterms, which are the rows that are 1.
- `M(0, 2, 4)` or `ΠM(0, 2, 4)`: the maxterms, which are the rows that are 0. Small `m` and capital `M` are different.
- `m(1, 3) + d(5-7)`: the same with don't-cares, the rows whose value does not matter.

Row numbers are decimal. The first variable is the highest bit: with A, B, C, row 6 is A = 1, B = 1, C = 0. If you enter no variables, the tool takes A, B, C and so on, as few as fit the highest row number. `F(A,B,C) = Σm(1,3)` sets the variables too.

### Example

`m(4,8,10,11,12,15) + d(9,14)` with the variables A, B, C, D has two shortest sums of products:

```
AB' + AC + BC'D'
AC + AD' + BC'D'
```

Both have 3 terms and 7 literals. The simplest product of sums is `(A + B)(A + C')(C + D')`.

## How your expression is read

NOT comes first, then AND, then OR or XOR, then implication, then "if and only if". The line "Read as" shows the expression with its brackets written out, except around NOT. Brackets are required where there is no agreed order: OR next to XOR or XNOR, as in `A OR B XOR C`, and NAND or NOR next to AND, OR, XOR or another NAND or NOR.

`AB` could be one variable or A AND B, so the tool asks. Write `A*B`, tick "Read AB as A AND B", or list the variables. Names that differ only in capital letters, such as `A` and `a`, are rejected. Put spaces around operators that are words: `notB` is a variable with that name, and the tool adds a note. A point between two digits, as in `1.0` or `I0.1`, is rejected, and so is a letter with a line above it, such as `ā`, unless you list it as a variable. For NOT write `A'` or `!A`.

For an expression, the variables are in alphabetical order unless you list them. The order matters only for the row numbers and the Karnaugh map.

## What "simplest" means

The fewest terms, and among those the fewest literals. A literal is a variable or its negation, so `AB' + C` has 2 terms and 3 literals. The result has two levels: ANDs joined by OR, or ORs joined by AND. A form with more levels, such as `A(B + C)` for `AB + AC`, or a circuit with XOR, NAND or NOR gates can be smaller. The tool does not look for those, and it does not list the algebra laws step by step.

## Limits

- At most 10 variables, with names of up to 30 characters.
- An expression can have 1,000 characters and 100 nested brackets, a list of row numbers 8,000 characters.
- At most 10 equally short forms and the first 100 prime implicants are listed.
- The Karnaugh map is shown for 2 to 4 variables.
- The search for the minimum stops after a fixed amount of work. The result is then called "Shortest found" instead of "Simplest": it is correct, but a shorter form could exist. This can happen with any function that has many prime implicants and few essential ones. It is common for irregular functions of 9 or 10 variables, less so with 8, and it did not happen in our tests of 3,575 functions of 6 and 7 variables.

## FAQ

<details>
<summary>Why are there several simplest forms?</summary>

Often different groups of terms cover the same rows at the same cost. The answer in a textbook can look different from this one, and both are right. The tool lists the others under "Just as short".

</details>

<details>
<summary>How are the results found?</summary>

With the Quine-McCluskey method. First it finds all prime implicants: the terms that cannot be made shorter. Then it searches for the cheapest set of them that covers every row that is 1. This gives the same answer as Petrick's method. The product of sums comes from doing the same with the rows that are 0.

</details>

<details>
<summary>What is an essential prime implicant?</summary>

One that covers a row no other prime implicant covers. It must be in every shortest sum of products. Don't-care rows do not count for this.

</details>

<details>
<summary>Why do the two forms differ on don't-care rows?</summary>

Each form uses the don't-cares in the way that makes it shortest, so one may give 1 where the other gives 0. On all other rows they are the same. The tool says so when it happens.

</details>

<details>
<summary>Why does XOR get longer?</summary>

Without XOR gates, `A XOR B` needs `AB' + A'B`, and each further variable doubles the number of terms. That is the shortest form with only AND, OR and NOT in two levels.

</details>
