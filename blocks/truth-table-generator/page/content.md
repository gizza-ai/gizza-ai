## What you can write

| Operator | Words | Symbols |
|---|---|---|
| Not | `NOT` | `!` `~` `¬`, or `'` after a name: `A'` |
| And | `AND` | `&` `&&` `*` `.` `·` `∧` `/\` |
| Or | `OR` | <code>&#124;</code> <code>&#124;&#124;</code> `+` `∨` `\/` |
| Exclusive or | `XOR` | `^` `⊕` |
| Not and, not or | `NAND`, `NOR` | `↑`, `↓` |
| Equal | `XNOR` | `⊙` |
| Implies | `IMPLIES` | `->` `=>` `→` |
| If and only if | `IFF` | `<->` `<=>` `↔` `≡` |

Words work in capital or small letters. The constants are `0`, `1`, `true` and `false`. `T` and `F` are variables.

### Example

`(A AND B) OR (NOT C)` gives:

```
A B C | (A AND B) OR NOT C
------+-------------------
0 0 0 | 1
0 0 1 | 0
0 1 0 | 1
0 1 1 | 0
1 0 0 | 1
1 0 1 | 0
1 1 0 | 1
1 1 1 | 1
```

## Which operator comes first

NOT comes first, then AND, then OR or XOR, then implication, then "if and only if". `A -> B -> C` means `A -> (B -> C)`. The line "Read as" shows your expression with all brackets written out.

Books and programming languages disagree about some combinations, so these need brackets:

- OR next to XOR or XNOR, as in `A OR B XOR C`
- NAND or NOR next to any operator except NOT, implication and "if and only if", as in `A NAND B NAND C`

## Names and variables

Names start with a letter and can have letters, digits and `_`, such as `x1` or `door_open`. Names that differ only in capital letters, such as `A` and `a`, are rejected. Columns are in alphabetical order unless you fill in the variables yourself.

`AB` could be one variable or A AND B, so the tool asks. Write `A*B`, or fill in the variables: `A, B` reads it as A AND B, and `AB` keeps it whole. Names in capitals or of two letters, such as `CLK` and `EN`, need this too, and so do names that contain a one-letter variable, such as `cat` next to `t`. `A'B`, `A(B+C)` and `(A+B)(C+D)`, written like this without spaces between them, are read as AND.

If you fill in the variables, the list must have every variable of the expression. Extra ones get a column too.

## Limits

- One expression with at most 1,000 characters and 100 nested brackets.
- At most 10 variables, which gives 1,024 rows. A name can have 30 characters.
- At most 20 intermediate steps. In the text table, long steps are numbered and explained below it.
- `=` and `==` are not supported, because they can mean several things. Use `<->` or `XNOR`.
- The tool does not simplify expressions.

## FAQ

<details>
<summary>How do I check whether two expressions are equivalent?</summary>

Put each one in brackets and `<->` between them: `(!(A | B)) <-> (!A & !B)`. They are equivalent if the result is always true, which the tool calls a tautology.

</details>

<details>
<summary>What are minterms and maxterms?</summary>

They are the row numbers where the result is 1 (minterms) or 0 (maxterms). To get the number of a row, read its variables as a binary number with the first column as the highest digit: A B C = 1 1 0 is row 6. The numbers depend on the order of the variables, but not on which row is printed first.

</details>

<details>
<summary>Why is an implication true when its first part is false?</summary>

`A -> B` only promises something for the case that A is true. If A is false, the promise is not broken, so the value is true. The only false row is A true and B false.

</details>

<details>
<summary>Does ^ mean AND or XOR?</summary>

Here it is always XOR, as in most programming languages. If you copied `p ^ q` from a logic text where it stands for ∧, write `p & q` instead. For ∨ write `|`, not the letter v.

</details>

<details>
<summary>What does XOR do with three or more values?</summary>

It works pair by pair, so `A XOR B XOR C` is true when an odd number of them are true. It does not mean "exactly one". In the same way, `A <-> B <-> C` does not mean that all three are equal.

</details>
