## How to use it

Write one expense or repayment on each line. There are three forms:

| Line | Meaning |
|---|---|
| `Ann paid 90 for Ann, Bob, Cy` | Equal shares for exactly these people |
| `Ann paid 90` | Shared by everyone who is named anywhere in the text (`for everyone` means the same) |
| `Bob gave Ann 20` | A repayment between two people |

What was bought can follow in brackets: `Ann paid 90 (dinner)` or `Ann paid 90 for Ann, Bob (dinner)`. It is shown in the result. A bullet or a number in front of a line, such as `- ` or `1. `, is skipped.

Somebody paid nothing and is not named yet? Add a line such as `Cy paid 0`.

You can also paste a CSV with the headings `payer`, `amount` and `for`, and a fourth one, `note`, if you want to say what was bought. An empty cell under `for` means everyone:

```
payer,amount,for,note
Ann,90,"Ann, Bob, Cy",Groceries
Bob,12.50,,Lunch
```

## Example

Ann paid 100 for all four, Bob paid 60 for Bob and Cy, and Cy paid 21 for Ann, Cy and Dee:

```
Ann paid 100
Bob paid 60 for Bob and Cy
Cy paid 21 for Ann, Cy, Dee
```

| Person | Paid | Share | Balance |
|---|---|---|---|
| Ann | 100 | 25 + 7 = 32 | +68 |
| Bob | 60 | 25 + 30 = 55 | +5 |
| Cy | 21 | 25 + 30 + 7 = 62 | -41 |
| Dee | 0 | 25 + 7 = 32 | -32 |

The balances add up to zero. Three payments settle them: **Cy pays Ann 41, Dee pays Ann 27, Dee pays Bob 5**.

## Limits

- **People:** at most 50, with names of at most 40 characters. Write `Person1`, not `Person 1`, and names instead of `I` or `me`.
- **Same name:** capitals do not matter, so `ann` and `Ann` are one person, with a note. `Anne` is another person.
- **After "for":** only people. Each of them pays, gives or receives money in some line, or has a capital letter and shares a cost with somebody who does. Anything else, such as `for dinner` or `for tacos and ramen`, is refused. For a person who pays nothing, add a line such as `Dee paid 0`.
- **In brackets or under `note`:** only what was bought. People, numbers, currencies and words such as `each` or `without` are refused there, because the text is not used for the split.
- **Amounts:** from 0 to 1,000,000,000 with at most two decimals. `1,500` is read as 1500 and `1,50` as 1.50, with a note, but not both in one text. `1.500` and `1 500` are refused.
- **Currency:** a sign or code such as `$`, `€` or `EUR` is optional. `$` and `USD` are the same. Two different currencies are refused, because there are no exchange rates here. `kr` is used in several countries, so it does not go together with `SEK` or `ISK`. JPY, KRW, VND and ISK are split in whole numbers.
- **CSV:** exactly these headings, in any order, separated by commas, semicolons or tabs. Put quotes around a cell that has the separator in it. A CSV has no repayments.
- **Size:** at most 300 lines and 30,000 characters.
- Any other line is an error with its line number.
- Not for unequal or percentage shares, items per person, tips or exchange rates.

## Questions

<details>
<summary>How is a balance calculated?</summary>

The balance is what you paid minus your own shares. Repayments that you gave are added, and repayments that you received are taken off. Above zero you get money back, below zero you owe money.

</details>

<details>
<summary>Is this the smallest possible number of payments?</summary>

Yes, for up to 20 people with an open balance, and for larger groups when many balances are equal. The tool looks for the most groups of people whose balances add up to zero, because each group needs one payment fewer than it has people. If a large group has too many different balances for this search, a note says that fewer payments may be possible.

</details>

<details>
<summary>Who pays the extra cent when a cost does not divide evenly?</summary>

The people who are named first. 100 among three people is 33.34, 33.33 and 33.33. For a cost that everyone shares, the order is the one in which the names first appear in the text.

</details>

<details>
<summary>Why does the person who paid have no share?</summary>

In a list of expenses, `Ann paid 60 for Bob and Cy` leaves Ann out: Bob and Cy owe 30 each. If Ann shares the cost too, write `Ann paid 60 for Ann, Bob, Cy`. The result always shows who shares each cost.

</details>

<details>
<summary>Does a repayment change the total?</summary>

No. The total counts only the costs. `Bob gave Ann 20` changes the balances of Bob and Ann.

</details>
