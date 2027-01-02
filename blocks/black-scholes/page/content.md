## Examples

**Price.** An asset costs 42. The strike is 40, the option expires in 6 months, the interest rate is 10% and the volatility 20%, with no dividends:

| | Call | Put |
|---|---|---|
| Price per share | 4.7594 | 0.8086 |
| Delta | 0.7791 | −0.2209 |
| Gamma | 0.04996 | 0.04996 |
| Vega, per 1% point of volatility | 0.08813 | 0.08813 |
| Theta, per calendar day | −0.01249 | −0.002066 |
| Rho, per 1% point of interest | 0.1398 | −0.05043 |

**Implied volatility.** A call with strike 20 and 3 months left trades at 1.875. The asset costs 21 and the interest rate is 10%. Leave the volatility empty and enter 1.875 as the market price of a call: the implied volatility is 23.4513% a year.

## Not for American options

Black-Scholes prices options that can only be exercised at expiry. Most options on single stocks and ETFs are American: they can be exercised at any time, and so can be worth more than the result here. The difference matters most for puts, and for calls just before a dividend. An American call on an asset without dividends is worth the same as a European one, if the interest rate is not negative. Most index options are European.

## What the numbers mean

- **Delta:** change in the option price if the asset price rises by 1.
- **Gamma:** change in delta if the asset price rises by 1.
- **Vega:** change in the option price if volatility rises by 1 percentage point, for example from 20% to 21%. Textbooks often give it per 1.00, which is 100 times as much.
- **Theta:** change in the option price as time passes, per day and per year. A day is a calendar day (the yearly value ÷ 365), or a trading day (÷ 252) if you choose trading days.
- **Rho and dividend rho:** change in the option price if the interest rate, or the dividend yield, rises by 1 percentage point.
- **Intrinsic value:** what exercising would pay if the option expired now. **Time value** is the rest of the price. It can be negative for a European option, because you cannot exercise early.
- **Break-even at expiry:** the asset price at which the option pays back its price, without interest.
- **Chance in the money:** N(d2) for a call. It is the risk-neutral probability that the model uses, not a forecast.

## How it is calculated

With asset price S, strike K, years T, interest rate r, dividend yield q and volatility σ:

- d1 = (ln(S/K) + (r − q + σ²/2) × T) ÷ (σ√T), and d2 = d1 − σ√T
- Call = S × e^(−qT) × N(d1) − K × e^(−rT) × N(d2)
- Put = K × e^(−rT) × N(−d2) − S × e^(−qT) × N(−d1)

The implied volatility is found by bisection: the price rises with volatility, so the search always ends, even far from the money.

## What you can enter

- **Prices:** above 0, with at most 12 digits before and 12 after the decimal point. A sign or code such as `$` or `EUR` is optional, must be the same in all prices, and nothing is converted. `1,500` is read as 1500 and `1.500` as 1.5, and a note says so. If another price has a decimal comma, such as `99,50`, both are refused as unclear. Write 5000, not `5k`, and 5.25, not `5 1/4`.
- **Time to expiry:** from today, at most 100 years. You can write the unit with the number, such as `6 months`; it then wins over the list. Count the days yourself, because dates are not read. Hours are a part of a day: 6 hours are `0.25 days`. A week is 7/365 year and a month 1/12 year. A plain number below 1 in days is refused, because 0.5 is often meant in years. 0 means that the option expires now.
- **Interest rate and dividend yield:** percent per year, continuously compounded, from −20% to 200%. `0.05` is refused, because it could be 0.05% or 5%. Write `5`, or `0.05%`. A rate i with yearly compounding is 100 × ln(1 + i/100) here: 5% becomes 4.879%.
- **Volatility:** percent per year, from 0% to 1000%. A number below 3 without the % sign is refused: `0.2` could be 0.2% or 20%, and `1.5` could be 1.5% or 150%.
- **Market price:** per share, not per contract. A contract for 100 shares that costs 250 is 2.50 per share. Choose whether it is for a call or a put, and leave the volatility empty.
- **Volatility and market price together:** you get the implied volatility, and the price and Greeks at your own volatility.

Each field takes at most 100 characters.

## Limits

- Volatility, interest rate and dividend yield are constant until expiry. Real markets show a different implied volatility for each strike.
- No market data, trading costs or taxes.
- Implied volatilities above 1000% are not searched for.
- This is a model result, not financial advice.

## FAQ

<details>
<summary>Why is there no implied volatility for my price?</summary>

A European option must cost more than its lower limit and less than its upper limit. For a call these are S × e^(−qT) − K × e^(−rT), or 0 if that is negative, and S × e^(−qT). Outside them, no volatility gives the price, and the message shows both limits. Common reasons are an old quote, an American option, a price per contract, or a wrong rate or dividend.

</details>

<details>
<summary>Why does the result say that the implied volatility is uncertain?</summary>

Deep in or far out of the money, the price hardly changes with volatility. A quote rounded to the cent then fits a wide range of volatilities. The note gives that range. The option on the other side with the same strike usually gives a better answer.

</details>

<details>
<summary>What if the stock pays a fixed dividend instead of a yield?</summary>

Subtract the present value of all dividends before expiry from the asset price, and leave the dividend yield empty. Example: the stock costs 40 and pays 0.50 in 2 and in 5 months, at an interest rate of 9%. Enter 39.0259. With strike 40, volatility 30% and 6 months, the call is worth 3.67.

</details>

<details>
<summary>Can I use it for currencies or futures?</summary>

Yes, for European options. For a currency, enter the exchange rate as the asset price and the foreign interest rate as the dividend yield. For a future, enter the futures price, and the same number for the dividend yield as for the interest rate; this is the Black-76 model.

</details>

<details>
<summary>Why does another calculator show a different theta or vega?</summary>

Usually because of the units. Theta can be per calendar day, per trading day or per year, and vega and rho per percentage point or per 1.00. Compare the prices first: if they agree, only the units differ.

</details>

<details>
<summary>Should I use calendar days or trading days?</summary>

Calendar days are the usual choice, with 365 a year. With trading days, count only the days on which the market is open: 30 trading days are about 6 weeks. Use the same way of counting for the volatility you enter.

</details>
