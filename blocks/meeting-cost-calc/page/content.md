## Example

Eight people who cost $60 per hour meet for one hour every week:

| Result | |
|---|---|
| Cost per meeting | $480.00 |
| Cost per year | $24,960.00 for 52 meetings |
| Cost per minute | $8.00 |
| Average per person | $60.00 |
| Working time | 8 person-hours, 416 per year |

## How it is calculated

- **Pay per hour** = salary per year ÷ paid hours per year. Pay per month is multiplied by 12 first, pay per week by 52. Pay per day is divided by 8 hours.
- **Time in the meeting** = people × pay per hour × length, added up over all groups
- **Preparation** = people × pay per hour × preparation time
- **Overhead** = percentage × (time in the meeting + preparation)
- **Cost per meeting** = all of these + extra costs
- **Cost per year** = cost per meeting × meetings per year

The cost per minute counts everyone's time in the meeting with overhead, but not preparation and extra costs. Amounts are rounded only when they are shown, so the parts can differ from the total by a cent.

## What you can enter

The first three fields are required: the number of people, their pay and the length of the meeting.

- **Number of people:** a whole number from 1 to 100,000. All of them get the same pay, so use an average, or enter the first group here and the others under "More people".
- **Pay per person:** `$60/hour`, `$800/day`, `€1200/week`, `€5000/month`, `$120,000/year` or `$120k/year`, from 0 to 10,000,000,000. Without a period it is per hour. A plain 1000 or more is refused, because it could be a salary.
- **Currency:** any sign or code, or none. Use one currency for all amounts; nothing is converted.
- **Length:** `45 min`, `1.5 h`, `1 h 30 min` or `1:30`, from 1 minute to 100 hours. A number without a unit is read as minutes from 15 up, and a note says so. Below 15 it is refused, because `2` could be hours. For several days, enter the working hours, such as `16 h`.
- **More people:** one group per line, with the number of people first, such as `2 x $120/hour`, `3 engineers at $80/hour` or `CEO: 1 x $250,000/year`. They are added to the number of people above. At most 200 groups, 20,000 bytes and 100,000 people in all.
- **How often:** the yearly numbers leave out no holidays or vacation. Enter the meetings per year yourself, from 1 to 10,000, if some are skipped or you need another rhythm. That number is used instead of the list.
- **Overhead:** 0 to 300%. It starts at 0, so only the pay you enter is counted. Write a factor with an x, such as `1.4x` for 40%. A plain number up to 3 is refused, because `1.4` could be either.
- **Preparation:** time per person before and after the meeting, for everyone, from 0 to 100 hours.
- **Extra costs:** the total for one meeting, not per person, from 0 to 10,000,000,000. No overhead is added.
- **Paid hours per year:** 500 to 4000. It starts at 2080, which is 40 hours for 52 weeks. It only matters for pay per week, month or year.
- **Commas and points:** `7,5` is read as 7.5, and a note says so. `1,500` is 1500. `1.500` is refused where it could be 1500 or 1.5, but it is 1500 for pay per week, month or year.

Each field, and each group, can have at most 100 characters. Sums, ranges, exponents and negative numbers are refused, and so is a result over 1,000,000,000,000.

## Limits

- The result is the price of the time, not of what else could have been done with it.
- Time to get back to work after a meeting is not included. Add it to the preparation time if you want to count it.
- Overhead is added to every group. If a contractor's rate already includes everything, take the overhead out of that rate first, or calculate the contractor separately.
- The tool does not know typical salaries.

## FAQ

<details>
<summary>How do I calculate the cost of a meeting?</summary>

Multiply the number of people by their pay per hour and by the length in hours. Ten people at $50 per hour in a meeting of 90 minutes cost 10 × 50 × 1.5 = $750. If the pay differs, do this for each group and add the results.

</details>

<details>
<summary>How do I turn a salary into an hourly rate?</summary>

Divide the yearly salary by the paid hours in a year. With 40 hours a week that is 52 × 40 = 2080 hours, so $100,000 is $48.08 per hour. Enter the salary as `$100,000/year` and the tool does this for you.

</details>

<details>
<summary>Should I use 2080 hours or fewer?</summary>

2080 is the usual number and counts paid vacation and holidays as work. Someone with six weeks off works about 1840 hours, so each hour really worked costs more. Enter the smaller number if you want that view.

</details>

<details>
<summary>How much overhead should I add?</summary>

An employee costs more than the salary: benefits, employer taxes, office and equipment. In the United States, benefits were 30% of what private employers paid for an hour of work in September 2026, according to the Bureau of Labor Statistics. That is about 43% on top of wages. Your finance team may have a number of its own.

</details>

<details>
<summary>Can I enter people with different salaries?</summary>

Yes. Enter the first group in the fields at the top and each other group on its own line under "More people", for example `Managers: 2 x $140,000/year`. You can mix hourly rates and salaries.

</details>

<details>
<summary>How can I make a meeting cheaper?</summary>

The cost grows evenly with the people, the length and the number of meetings. Cutting an hour to 45 minutes, inviting six people instead of eight at the same pay, or meeting 39 times a year instead of 52 each saves 25% of the time cost.

</details>
