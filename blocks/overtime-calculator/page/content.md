## Examples

**US federal.** `Mon-Thu 9, Fri 10` is 46 hours. At $12 an hour that is 40 regular hours for $480.00 and 6 overtime hours for $108.00, together $588.00. The [federal regulations](https://www.law.cornell.edu/cfr/text/29/778.110) use the same example.

**California.** `Mon 10, Tue 13, Wed 8, Thu 8, Fri 7:30` at $20 an hour:

| | Hours | Pay |
|---|---|---|
| Regular | 39:30 | $790.00 |
| Overtime x 1.5 | 6:00 | $180.00 |
| Double time x 2 | 1:00 | $40.00 |
| Total | 46:30 | $1,010.00 |

Under the federal rules the same week has 6:30 of overtime and no double time.

**Flex-time.** `Mon 9, Tue 6, Wed 8:30, Thu 8, Fri 8` with a schedule of `Mon-Fri 8` and a balance of `-1:30` is 1:30 over the schedule and 2:00 of undertime. The new balance is -2:00.

## The rules

| | 1.5 times the rate | 2 times the rate |
|---|---|---|
| US federal | over 40 hours in the workweek | never |
| California | over 8 hours in a day; over 40 regular hours in the workweek; the first 8 hours on the seventh consecutive day of the workweek | over 12 hours in a day; over 8 hours on that seventh day |
| Custom | over your own daily or weekly limit | over your own daily limit |

Sources: [US Department of Labor, fact sheet 23](https://www.dol.gov/agencies/whd/fact-sheets/23-flsa-overtime-pay) and [California Department of Industrial Relations, overtime FAQ](https://www.dir.ca.gov/dlse/faq_overtime.htm).

**No hour is counted twice.** Hours that are already daily overtime do not count again towards the weekly limit. Five days of 10 hours in California are 40 regular and 10 overtime hours, not 20. The state explains this in an [opinion letter](https://www.dir.ca.gov/dlse/opinions/2000-01-19.pdf). Custom limits work in the same way.

**One week at a time.** Under US law, hours may not be averaged over two or more weeks. 45 hours in one week and 35 in the next are 5 hours of overtime, even though the average is 40. Calculate each week separately.

**The workweek is fixed.** It is seven days in a row that always start on the same day, chosen by the employer. California uses Sunday if the employer has not set one. The seventh-day rule applies only if you worked on all seven days of one workweek. Seven days in a row across two workweeks do not count.

## What you can enter

- **Hours for each day**, first day first: `8, 8, 10, 8, 9`. Write `0` for a day off.
- **With the names of the days:** `Mon-Thu 8, Fri 9:30, Sat 4`
- **The total of the week:** `46`, or `20 per week` for a value of 24 or less. This is not enough for rules with a daily limit.
- **Hours and minutes** as `7:30` or `7h 30m`, **decimal hours** as `7.5` or `7.3h`

`7.30` is refused, because it can mean 7:30 or 7.3 hours, which is 7:18. `7.25` and `7.50` are read as decimals, and a note says so. Write decimals with a point: `7,5` can also be two days.

**Limits.** At most 7 days, 24 hours a day and 1000 characters. Pay is above 0 and at most 10000 per hour, breaks are 0 to 240 minutes, and the balance is from -10000 to 10000 hours. Custom rates are from 1 to 10 times the normal rate.

**Rounding.** Hours are not rounded. Regular, overtime and double-time pay are each rounded to the cent and then added.

## Which hours count

- **Meal breaks** are normally unpaid if they last 30 minutes or more and you are free from all duties. Leave them out, or enter the break to subtract it from every day with work.
- **Short breaks** of 20 minutes or less count as working time under [federal rules](https://www.dol.gov/agencies/whd/fact-sheets/22-flsa-hours-worked).
- **Sick days, holidays and vacation** do not count, even if they are paid. Enter `0`.
- **Overtime without permission** counts. The employer must pay for it.
- **Night shifts:** hours belong to the workday in which they are worked. A workday is a fixed period of 24 hours, often from midnight to midnight.

## Undertime and flex-time

Enter your scheduled hours to compare. With hours for each day, the days are compared one by one: an hour more on Monday and an hour less on Tuesday show up as both. With a total, only the whole week is compared.

The balance is the balance before this week, plus hours worked, minus hours scheduled. If your overtime is paid out, use the balance without it, which is in the note below the result. In the United States, private employers generally have to pay overtime to employees who are not exempt. They cannot replace it with time off in a later week.

## Limits of this tool

This is an estimate, not legal advice.

- **Exempt employees** get no overtime. Whether you are exempt depends on your duties and pay, not on your job title.
- **Not covered:** alternative workweek schedules (such as four days of 10 hours), make-up time, union contracts, and the special rules for some occupations.
- **Other states** can have their own limits. Enter them as custom limits.
- **The rate** must be the regular rate. It includes shift differentials and most bonuses.
- Pay is before tax.

## FAQ

<details>
<summary>What is time and a half?</summary>

One and a half times your regular rate. At $20 an hour it is $30. Double time is $40.

</details>

<details>
<summary>I have two different rates of pay. What do I enter?</summary>

The weighted average: all pay without overtime, divided by all hours. For 32 hours at $11 and 10 hours at $9 it is $442 / 42 = $10.52. California uses this example in its FAQ.

</details>

<details>
<summary>I am paid a salary. Can I use this?</summary>

Only if you are not exempt. In California, divide the weekly salary by 40 to get the hourly rate. Under federal law, divide it by the number of hours that the salary is meant to cover, and note that the salary has then already paid the normal rate for those hours.

</details>

<details>
<summary>Do I get overtime for working on a weekend or a holiday?</summary>

Not for that reason alone under these rules. The hours count like all others. Your contract may give more.

</details>

<details>
<summary>I only have start and end times. What do I do?</summary>

Work out the hours of each day first. From 9:00 to 17:30 with an unpaid break of 30 minutes is 8:00.

</details>

<details>
<summary>Why does the seventh day depend on the start of the workweek?</summary>

The rule is about the seventh day of the employer's workweek. If the workweek runs from Sunday to Saturday, the seventh day is Saturday. Choose the first day if it is not the first one you list.

</details>
