## Example

An income of $90,000 a year, $400 a month in other debts and $60,000 to put down. The mortgage costs 6.5% over 30 years, property tax is 1.1% and insurance 0.5% of the price per year, and mortgage insurance is 0.5% of the loan per year:

| | |
|---|---|
| Highest home price | $310,288 |
| Loan | $250,288 |
| Loan payment | $1,581.99 per month |
| Property tax | $284.43 per month |
| Home insurance | $129.29 per month |
| Mortgage insurance | $104.29 per month |
| Housing in total | $2,099.99 per month, 28% of income |

The front-end limit sets this price. Housing may take 28% of $7,500, which is $2,100. The back-end limit would allow more: 36% of $7,500 is $2,700, minus $400 of debts leaves $2,300. With $900 of debts the back-end limit takes over, and the price drops to $284,718.

## How it is calculated

- **Front-end limit:** income per month × 28%. This is the most that housing alone may cost.
- **Back-end limit:** income per month × 36%, minus your other debt payments.
- **Housing budget:** the lower of the two.
- **Housing cost:** loan payment + property tax + home insurance + HOA fees + mortgage insurance.
- **Loan payment:** loan × i ÷ (1 − (1 + i)⁻ⁿ), with i the yearly rate ÷ 12 and n the number of months. At 0% it is the loan ÷ n.

Tax and insurance depend on the price, and the price depends on them. The tool solves for the price at which the housing cost fits the budget exactly, then rounds it down to a whole unit. The amounts in the list are rounded one by one, so their sum can differ by a cent or two.

Mortgage insurance is counted only if you enter a rate, and only while the down payment is under 20% of the price. Sometimes the price stops exactly where the down payment is 20%, because one step further the insurance would not fit. The result says so.

If your debts or fees leave no room for a housing payment, the result says that no price fits, and by how much the debts are over the limit.

## What you can enter

- **Income:** before tax, with its period: `$90,000/year`, `7500/month`, `1700/week` or `3400 every two weeks`. Without a period it is refused, because `90000` could be per year or per month. Add several incomes with `+`, each with its period.
- **Other debts:** payments per month for loans, cards and support, such as `500` or `350 + 150`. Not the balance you owe, and not your current rent.
- **Down payment:** `60000`, `60k` or `20%`, from 0% to 90% of the price. A plain number up to 100 is refused, because `20` could be 20%.
- **Interest rate:** `6.5` or `6.5%`, from 0% to 100%. A plain number between 0 and 1 is refused, because `0.065` could mean 6.5%. A plain number above 25 gets a note, and so does an APR, because it includes fees.
- **Loan term:** 1 to 50 years, such as `30`, or `180 months`.
- **Property tax and home insurance:** a percentage of the price per year, such as `1.1%` (up to 10%), or an amount such as `4800/year` or `400/month`, which stays the same whatever the price. A plain number is refused. If you leave them empty they are not counted, and the price comes out too high.
- **HOA fees:** per month, or `1800/year`.
- **Mortgage insurance:** the yearly rate as a percentage of the loan, up to 5%. A plain number below 0.1 is refused.
- **Limits:** 1% to 100% of income. `none` switches the front-end limit off. A plain number of 1 or less is refused, and a back-end limit above 50% gets a note.
- **Currency:** a sign or code is optional and must be the same everywhere. Nothing is converted.
- **Commas and points:** `1,500` is 1500 and `1.500` is refused, because it could be 1500 or 1.5. `6,5` is read as 6.5, with a note. `60k` is 60000, but `1.5M` is refused.

Each field takes at most 200 characters, up to 20 amounts joined with `+` (income and debts only) and amounts up to 1,000,000,000,000. Ranges and other calculations are refused.

## Limits

- This is an estimate, not a lender's decision. Lenders also look at your credit score, savings, job history and the type of loan.
- Closing costs are not counted. They are often 2% to 5% of the price, so keep that money apart from the down payment. Upfront fees, such as the one for FHA loans, are not counted either.
- It counts a fixed rate, charged monthly as in the US. Canadian mortgages compound twice a year, which gives a slightly different payment.
- Repairs, utilities, childcare and groceries are not part of the 28/36 rule. A price within the limits can still be too much for your budget.

## FAQ

<details>
<summary>What is the 28/36 rule?</summary>

A common guideline for mortgages. Housing should cost at most 28% of your income before tax, and housing plus all other debt payments at most 36%. The first is called the front-end ratio, the second the back-end ratio or debt-to-income ratio (DTI).

</details>

<details>
<summary>How much house can I afford on $90,000 a year?</summary>

In the example above, about $310,000 with $60,000 down at 6.5%. The interest rate matters a lot: at 5.5% the same buyer gets to $331,948. Enter your own rate, taxes and debts.

</details>

<details>
<summary>Which limits do FHA and VA loans use?</summary>

FHA loans usually allow 31% for housing and 43% with debts. VA loans look mainly at 41% with debts, so enter `none` as the front-end limit. Conventional lenders often accept more than 36%, depending on your credit and savings. Ask the lender which limits apply.

</details>

<details>
<summary>Why does the calculator say that no price fits?</summary>

Your debt payments already use up the whole back-end limit, or fees and fixed costs use up the housing budget. Check that you entered monthly payments, not the total you owe, and that the period of your income is right.

</details>

<details>
<summary>Why is my price lower than on other websites?</summary>

Many calculators use higher limits, such as 43%, or leave out property tax, home insurance and mortgage insurance. Compare the limits and costs listed under "Counted with" in the result.

</details>
