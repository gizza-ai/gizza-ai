## Example

You change from 225/45R17 to 235/40R18:

| | 225/45R17 | 235/40R18 | Change |
|---|---|---|---|
| Diameter | 24.97 in (634.3 mm) | 25.40 in (645.2 mm) | +1.72% |
| Circumference | 78.45 in (1993 mm) | 79.80 in (2027 mm) | +1.72% |
| Sidewall | 3.99 in (101.3 mm) | 3.70 in (94.0 mm) | -7.2% |
| Revolutions per mile | 808 | 794 | -1.7% |

At 60 mph on the speedometer you really drive 61 mph. For a true 60 mph the speedometer must show 59 mph.

## Larger tires: you drive faster than the speedometer shows

The speedometer counts turns of the wheels. A larger tire goes further with each turn, so the true speed is **higher** than the one shown, and the odometer counts too few miles. With a smaller tire it is the other way round.

## How it is calculated

- **Diameter in mm** = rim in inches × 25.4 + 2 × width × profile ÷ 100
- **Circumference** = diameter × π
- **Revolutions per mile** = 1,609,344 ÷ circumference in mm
- **True speed** = speed shown × new diameter ÷ original diameter
- **Speedometer error** = (speed shown − true speed) ÷ true speed

## What you can enter

Type each size as it is on the sidewall. One size per field, at most 100 characters.

- **Metric sizes:** `225/45R17`, `P225/45ZR17 94W`, `LT265/70R17`, or just `225 45 17`. Width 50 to 600 mm, profile 15 to 100%. In sizes such as `245/680R19`, the second number is the overall diameter in mm (400 to 1600).
- **Inch (flotation) sizes:** `31x10.50R15` is 31 inches tall and 10.5 inches wide. Diameter 12 to 60 in, width 3 to 30 in. `31x1050R15` is read as 10.50, and a note says so.
- **Rims:** 4 to 30 inches in steps of 0.5, or 300 to 700 mm for a few older tires such as `190/65HR390`.
- **Sizes without a profile:** `185R14C`, `7.50R16LT` or `11R22.5`. The diameter of common ones comes from the tables in EU Directive 92/23/EEC. Other sizes are refused, because their diameter cannot be calculated.
- **A diameter from a data sheet:** 400 to 1600 mm, such as `803 mm` or `31.6 in`. Width and sidewall are then unknown. `20 in` is refused because it could be the rim; write `diameter 20 in`.
- **Speed:** 1 to 500 in mph or km/h, with at most 2 decimals. A unit typed with the number, such as `100 km/h`, is used instead of the one in the list.

If both sizes include a load index and speed rating, such as `94W`, a note warns when the new tire has a lower one. Other text after the size is ignored, and a note says so. Letter sizes such as `E78-14` and bicycle sizes are not supported.

## Limits

- The result comes from the size alone. Real tires of the same size differ by some millimetres between makers and get smaller as they wear.
- **Inch sizes are nominal.** A 31x10.50R15 often measures about 0.5 in (12 mm) less than 31 in. For a closer result, enter the diameter from the maker's data sheet.
- **Revolutions per mile are for a tire without load.** Tire makers list about 3% more, because a loaded tire flattens at the bottom. Compare calculated figures only with calculated ones.
- The speedometer is assumed to be exact with the original tires. Most show a little more than the true speed.
- The tool does not check whether a tire fits your car or rim, is sold, or is legal where you live.

## FAQ

<details>
<summary>How do I read a tire size such as 225/45R17 94W?</summary>

The tire is 225 mm wide. Its sidewall is 45% of that width, so 101 mm. R means radial, and the tire fits a 17 inch rim. 94 is the load index, 670 kg per tire, and W is the speed rating, up to 270 km/h (168 mph).

</details>

<details>
<summary>How much may the diameter change?</summary>

A common rule of thumb is no more than 3% from the original size. The result has a note when the change is larger. What is allowed depends on the car and the country, so check the owner's manual or ask a tire shop.

</details>

<details>
<summary>Can I get a speeding ticket because of larger tires?</summary>

Yes, that is possible. With tires that are 5% larger, 70 mph on the speedometer is really 73.5 mph. Many speedometers show a little too much from the factory: UN Regulation 39, used in Europe and many other countries, does not let them show less than the true speed. Larger tires can use up that margin.

</details>

<details>
<summary>Why do the makers' revolutions per mile differ from these?</summary>

A tire under load is slightly flattened where it touches the road, so it rolls less far per turn than its diameter suggests. Makers list figures for a loaded tire, usually about 3% higher than the calculated ones. For the difference between two tires this hardly matters, because it affects both.

</details>

<details>
<summary>What is the metric size of a 33 inch tire?</summary>

There are several. 285/70R17 is 32.7 inches tall, 275/70R18 is 33.2 inches and 275/60R20 is 33 inches. Enter one of them next to `33x12.50R17` to see the differences.

</details>
