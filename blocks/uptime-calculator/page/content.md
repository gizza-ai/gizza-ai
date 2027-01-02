## How to use it

1. Enter the value:
   - an **availability** as `99.9%`, `99,9 %`, `0.999`, `three nines` or `four and a half nines`;
   - a **downtime** as `43m12s`, `4h`, `90 min`, `1 day 2 hours` or `0:43:12`;
   - **several services** as `99.9%; 99.95%`, one per line, or `2 x 99%` for equal ones.
2. Choose what to **calculate**: the downtime that an availability allows, the availability that follows from a downtime, or several services together.
3. Choose the **period** of the main answer: day, week, month, year, or a length such as `90 days`. The table for day, week, month and year is always there.
4. Change the days in a month or a year if your contract counts them differently.

## Example

A service promises 99.9% a month. A month of 30 days has 2,592,000 seconds, and 0.1% of that is 2,592 seconds: **43 min 12 s** of downtime.

The other way round, 4 hours down in the same month is 100% − 14,400 ÷ 2,592,000 = **99.444444%**.

## Common targets

With a month of 30 days and a year of 365 days:

| Availability | Per day | Per week | Per month | Per year |
| --- | --- | --- | --- | --- |
| 99% (two nines) | 14 min 24 s | 1 h 40 min 48 s | 7 h 12 min | 3 d 15 h 36 min |
| 99.9% (three nines) | 1 min 26.4 s | 10 min 4.8 s | 43 min 12 s | 8 h 45 min 36 s |
| 99.95% | 43.2 s | 5 min 2.4 s | 21 min 36 s | 4 h 22 min 48 s |
| 99.99% (four nines) | 8.64 s | 1 min 0.48 s | 4 min 19.2 s | 52 min 33.6 s |
| 99.999% (five nines) | 0.864 s | 6.048 s | 25.92 s | 5 min 15.36 s |

## Services in series and in parallel

- **In series**, all services must work, such as a website that needs its database. Multiply the availabilities: 99.9% × 99.95% = 99.85005%.
- **In parallel**, one working service is enough, such as two equal servers. Multiply the unavailabilities: 100% − 1% × 1% = 99.99%.

Both assume that the services fail independently. For a system with both kinds, calculate the parallel part first and enter its result in series with the rest.

## Limits

- An availability is from 0% to 100%, with at most 12 decimals. Without a % sign, a number of 1 or less is a fraction (`0.999` is 99.9%, `1` is 100%) and a number above 1 is a percentage. A note says which.
- A comma between two digits is a decimal mark, so `99,95` is one number. If the number also has a point, as in `99.9,99.95`, the comma separates two. A semicolon always works.
- At most 100 services in series, 20 in parallel, and 5000 characters. Leave out names. A count such as `2 x 99%` needs the % sign.
- A downtime needs a unit: w, d, h, m or min, s, or ms. Write the largest unit first and each unit once, with at most 6 decimals, in the last part only. `1:30` is read as 1 hour and 30 minutes, with a note. Add up separate outages first.
- A period is from 1 second to 3660 days. `3 months`, `quarter` and `3m` are refused: write the number of days.
- A month has 28 to 31 days and a year 365 to 366, with at most 6 decimals.
- The calculation is exact. An availability with more than 12 decimals is rounded down, so a missed target never looks met. Times with more decimals than shown are rounded down too.
- It does not know the credit rules of any provider, does not use MTBF or MTTR, and does not measure uptime.

## Questions

<details>
<summary>How much downtime does 99.9% allow?</summary>

In a day 1 min 26.4 s, in a week 10 min 4.8 s, in a month of 30 days 43 min 12 s, and in a year of 365 days 8 h 45 min 36 s.

</details>

<details>
<summary>Why does another calculator say 43 min 50 s a month?</summary>

It uses the average month of 30.4375 days, which is 365.25 ÷ 12. Enter `30.4375` as the days in a month and `365.25` as the days in a year to get the same: 43 min 49.8 s. Your contract decides which period counts.

</details>

<details>
<summary>What is "three and a half nines"?</summary>

People use it for 99.95%, and four and a half nines for 99.995%. Strictly, on a logarithmic scale, 99.95% is only 3.3 nines. This calculator uses the common meaning and says so.

</details>

<details>
<summary>Why is the total in series lower than each service?</summary>

Every service adds its own downtime, and the system is down whenever one of them is. Ten services of 99.9% in series give about 99%.

</details>

<details>
<summary>Are two servers of 99% really 99.99% together?</summary>

Only if they fail independently and one takes over at once. A shared power supply, network, release or configuration error can stop both, so the real figure is usually lower.

</details>

<details>
<summary>Does planned maintenance count as downtime?</summary>

That depends on the agreement. Many contracts leave out announced maintenance. Enter only the downtime that counts under yours.

</details>
