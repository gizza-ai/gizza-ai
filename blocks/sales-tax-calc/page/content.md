## Examples

| You have | Amount | Rate | The amount is | Result |
|---|---|---|---|---|
| A net price of £100, 20% VAT | `£100` | `20` | without tax | VAT £20.00, gross £120.00 |
| A total of £180 with 20% VAT | `£180` | `20` | with tax | VAT £30.00, net £150.00 |
| A receipt over $858, 7.25% sales tax | `$858` | `7.25` | with tax | tax $58.00, price before tax $800.00 |
| €11.50 of VAT at 23% | `€11.50` | `23` | the tax | net €50.00, gross €61.50 |

**Net** is the price without tax, **gross** the price with tax.

## How it is calculated

- **Add tax:** tax = net × rate ÷ 100, and gross = net + tax.
- **Take tax out:** tax = gross × rate ÷ (100 + rate), and net = gross − tax.
- **From the tax:** net = tax × 100 ÷ rate, and gross = net + tax.

Taking 20% off a price with 20% tax is a common mistake. The tax was 20% of the smaller net price, so it is one sixth of the gross price: £30 of £180, not £36.

The arithmetic is exact, and only the calculated amount is rounded. Net plus tax is always exactly the gross price.

## What you can enter

- **Amount:** one number, with or without a currency sign or a code such as `EUR`. `1,234.50`, `1.234,50`, `1 234,50` and `12,34,567` all work, also with a leading `+`. At most 15 digits before the decimal point, 6 decimals and 100 characters. A negative amount is a refund.
- **1,500** is read as 1500, and a note says so. **1.500** is refused, because it could be 1500 or 1.5: write `1500` or `1.5000`. For BHD, JOD, KWD, LYD, OMR and TND, which have 3 decimals, it is the other way round: `1.500 KWD` is 1.5 and `1,500 KWD` is refused.
- **50 100** is refused, because it could be two amounts: write `50100`. With a currency or decimals, as in `1 500 EUR` or `1 234,50`, a space separates thousands, and a note says so.
- **Rate:** in percent, from 0 to 1000 with at most 6 decimals. `0.2` is refused, because it could be 0.2% or 20%: write `0.2%` or `20`. A comma is a decimal mark.
- **Several rates** on the same price are added up: `5 + 9.975`, or state + county + city, at most 10. The result also shows the tax of each. If all of them are below 1, add the % sign: `0.5% + 0.5%`.
- **Decimals:** automatic is 2, or 0 for currencies such as JPY and KRW, 3 for BHD, JOD, KWD, LYD, OMR and TND, or as many as the amount has if that is more. You cannot set fewer than the amount has. The ¥ sign is read as yen, unless the amount is written with decimals: `¥198` is yen, `¥198.00` is yuan. Write `CNY` for yuan.

## Limits

This tool has no table of tax rates and does not know which goods are taxed or exempt. Rates change and depend on the place and the product, so look up yours with the tax authority. It does not handle a tax that is charged on top of another tax in one step: add the first tax, then use the result as the amount for the second.

## FAQ

<details>
<summary>How do I find the price before tax from a total?</summary>

Enter the total and the rate, and choose "The price with tax: take tax out". By hand, divide the total by 1 plus the rate: $858 ÷ 1.0725 = $800 for a rate of 7.25%.

</details>

<details>
<summary>Why does adding the tax again give a total that is one cent off?</summary>

Prices and taxes are whole cents, so some totals cannot come from adding tax to a price. £9.99 with 20% VAT contains £1.67 of VAT, which leaves £8.32. But 20% on £8.32 gives £9.98, and on £8.33 it gives £10.00. The tax contained in £9.99 is still right, and a note tells you when this happens.

</details>

<details>
<summary>Why does my receipt show a slightly different tax?</summary>

The shop may round the tax for each item, or for each of several taxes, and then add up. This tool rounds once, on the amount you enter. If you add up several rates, a note says when rounding each one gives another total. Enter the items one by one to check a receipt that rounds per item.

</details>

<details>
<summary>Which rounding should I choose?</summary>

Rounding to the nearest cent, with half a cent going up, is usual for sales tax in the US and VAT in the UK. In Japan many shops drop the fraction of a yen; choose "Down" for that. UK businesses may round down the total VAT on an invoice to a whole penny, but retailers may not. Check the rule that applies to you.

</details>

<details>
<summary>What is the difference between sales tax and VAT?</summary>

Sales tax is charged once, on the sale to the final buyer, and US prices are usually shown without it. VAT and GST are charged at every stage, and businesses claim back what they paid. In many countries with VAT, shop prices already include it. The calculation for a single price is the same.

</details>

<details>
<summary>How do I find the rate if I know both prices?</summary>

Divide the tax by the net price and multiply by 100. For $70 before tax and $74.55 with tax: 4.55 ÷ 70 × 100 = 6.5%. Because the tax was rounded, the result for a small price is only approximate.

</details>
