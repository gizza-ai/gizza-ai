## How to use it

1. Under **Calculate**, choose what you want to know: the payment, the future value, the present value, the rate or the number of payments.
2. Choose a **mode**. Loan, savings and payout set the plus and minus signs for you. With "signed" you write them yourself, as on an HP-12C or in Excel.
3. Fill in the other four values. An amount that you leave empty counts as 0.
4. Check how often payments are made, and whether that is at the end or at the beginning of a period.

## Example

You borrow 200,000 for 30 years at 6% a year and pay every month. Choose PMT and mode loan, and fill in `30 years`, `6%` and `200000`.

- N is 30 × 12 = 360 payments, and the rate is 6% / 12 = 0.5% per month.
- The payment is **-1,199.10**: you pay 1,199.10 at the end of each month.
- The 360 payments add up to 431,676.38, so you pay **231,676.38** in interest.

Other results that you can check:

| Question | Values | Answer |
|---|---|---|
| What do savings grow to? | savings, 120 months, 5%, PV 10,000, PMT 200 | FV 47,526.55 |
| How long to save 100,000? | savings, 7%, PMT 500, FV 100,000 | N 132.93 |
| What rate does a loan have? | loan, 60 months, PV 20,000, PMT 400 | 7.4201% a year |
| What are ten yearly payments worth? | signed, 1 payment a year, N 10, 4%, PMT -1,000 | PV 8,110.90 |
| The same, paid at the beginning of each year | | PV 8,435.33 |

In the terminal, the first example is:

```
gizza tool tvm-calculator solve_for=payment mode=loan periods="30 years" rate=6% present_value=200000
```

## Plus and minus

**Money that you receive is positive, and money that you pay is negative.** The result always follows this rule, in every mode. Mistakes with it are the most common problem with a financial calculator.

| Mode | PV | PMT | FV |
|---|---|---|---|
| Loan | you receive it (+) | you pay it (-) | you still owe it at the end (-) |
| Savings | you pay it in (-) | you pay it in (-) | you receive it (+) |
| Payout | you pay it in (-) | you receive it (+) | what is left, you receive it (+) |
| Signed | your own sign | your own sign | your own sign |

In the first three modes, write amounts without a sign. A minus sign is an error on money that you receive. On money that you pay it changes nothing, and a note says so.

## The formula

PV × (1 + i)^N + PMT × (1 + i × b) × ((1 + i)^N - 1) / i + FV = 0

- i is the rate per period. With 12 payments a year and interest added 12 times a year, it is the yearly rate / 12. In general it is (1 + r/c)^(c/p) - 1, with r the yearly rate, c how often interest is added and p the payments per year.
- b is 1 if payments are at the beginning of a period, and 0 at the end.
- Without interest (i = 0) the equation is PV + PMT × N + FV = 0.

PV, PMT, FV and N follow directly from it. The rate does not, so it is found by narrowing down between -99.99% and 1,000,000% per period. If only a rate outside these limits fits, the message says so.

### Input that can be read in two ways

- **`0.05`** as a rate is an error, because it could be 0.05% or 5%. Write the % sign, or 5.
- **`6% monthly`** is an error, because it could be 6% a month, or 6% a year compounded monthly. `0.5% per month` is clear.
- **`30`** as N is 30 payments, with a note. For years write `30 years`.
- **`200.000`** is an error, because it could be 200 or 200,000. `1,199.10` and `1.199,10` are both clear.
- **`2000,000`** and **`20,0000`** are errors, because a comma for thousands may be missing or in the wrong place. `1,500` is 1500.
- **`200,00`** is 200, with a note, because the comma is a decimal mark in many countries. A rate of `6,125` is 6.125%, also with a note.
- **`5m`** is an error, because it could be thousand or million. `5k` and `5 million` work.

## Limits

- N up to 100,000 payments, amounts up to 10^12, results up to 10^15, and a rate above -100% and at most 10,000% a year.
- At most 100 characters in each field.
- All payments are equal and regular. For uneven cash flows use an NPV and IRR calculator, and for a table with every payment an amortization schedule.
- Fees and the legal APR are not included. This is not financial advice.

## FAQ

<details>
<summary>Why does it say that no rate or no N fits?</summary>

Usually the signs are wrong. If PV, PMT and FV are all positive, you would only receive money, and no rate can make that add up. Choose mode loan or savings, or put a minus sign before what you pay.

For N there is another reason: a loan payment that is not larger than the interest of the first period never brings the debt down. The message then shows how large the payment must be.

</details>

<details>
<summary>What does an N such as 132.93 mean?</summary>

After 132 payments of 500 you do not have 100,000 yet, and with 133 you have a little more. The result shows both amounts, and the smaller last payment with which you end exactly at your goal: 427.68. The totals use this last payment. An HP-12C rounds N up and shows 133.

</details>

<details>
<summary>Why does my bank show a slightly different total?</summary>

A bank rounds the payment to whole cents and corrects the difference in the last payment. The totals here use the payment before rounding. Banks may also count days, or add fees.

</details>

<details>
<summary>Which rate should I enter: nominal or effective?</summary>

Enter the nominal rate per year, the usual way to quote a loan in the US. If you have an effective rate, such as an APY, an AER, or an APR in the EU or the UK, set "Interest is added" to 1 time a year. The result shows the effective rate in both cases.

</details>

<details>
<summary>How do I calculate a Canadian mortgage?</summary>

Set "Interest is added" to 2 times a year and leave the payments at 12 a year, or 52 for weekly payments. A mortgage of 358,726.15 at 5.29% over 25 years with weekly payments then costs 494.40 a week.

</details>

<details>
<summary>Can there be two rates?</summary>

Yes, if PV and FV have the same sign and PMT the other one. For example, you pay 1,000, receive 300 a year for ten years, and then pay 1,500. Both -12.64% and 20.69% a year fit. The one nearest to 0 is the answer, and a note gives the other.

</details>
