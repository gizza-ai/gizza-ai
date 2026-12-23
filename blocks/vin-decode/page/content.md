## What the VIN tells you

A VIN (vehicle identification number) has 17 characters. This tool splits it into its parts and explains them:

| Position | Meaning |
|---|---|
| 1-3 | Manufacturer code, which also gives the country |
| 4-8 | Vehicle details, in a code each maker defines |
| 9 | Check digit |
| 10 | Model year |
| 11 | Assembly plant |
| 12-17 | Serial number |

### Example

`1HGCM82633A004352` gives:

- **Model year:** 2003
- **Country:** United States (North America)
- **Make:** Honda
- **Manufacturer:** Honda Development & Manufacturing of America, LLC (formerly Honda of America Mfg., Ohio)
- **Vehicle type:** Passenger car
- **Check digit:** VALID (3)

## Limits

- Enter one full VIN at a time, at most 100 characters including separators. Lower case, spaces, hyphens, asterisks and a leading "VIN:", "VIN number" or "VIN no." are fine. Partial VINs are not supported.
- Vehicles from before 1981 have shorter numbers with no common format, so they can't be decoded.
- The country is where the manufacturer code is registered. The vehicle may have been built elsewhere.
- The built-in table has about 2,100 manufacturer codes. It is most complete for vehicles sold in the US. If a code is missing, you still get the year, country and check digit.
- The manufacturer is the company that builds the vehicles, mostly under its present name, so a 1990s Dodge shows FCA US LLC.
- Some makes share a manufacturer code. If the rest of the VIN doesn't tell them apart, all of them are listed.
- Model, trim, engine, recalls, owners and accident history are not included. They need an online database.

## FAQ

<details>
<summary>Why do I get two possible model years?</summary>

The year code repeats every 30 years: `G` is both 1986 and 2016. On cars and light trucks (up to 10,000 lb gross weight rating) made for the US or Canada, position 7 settles it: a digit means 1980-2009, a letter means 2010-2039. Heavy trucks, buses, motorcycles and trailers don't follow that rule, and neither do cars made for other markets: a 2019 European Audi can have a digit there. In those cases the tool shows both years. It leaves out years later than next year and years before the make existed.

</details>

<details>
<summary>What does "likely" or "unconfirmed" mean next to the year?</summary>

**Likely** means one year fits best, but the VIN can't prove it, for example because a heavier version of the truck would follow a different rule. **Unconfirmed** means the year may not be in the VIN at all. Either the check digit fails, so a character may be mistyped, or the maker is not known to follow the US rules. **Not known** means position 10 holds no possible year. That is normal for a European Mercedes-Benz, which has the steering side there.

</details>

<details>
<summary>The check digit does not match. Is the VIN fake?</summary>

Not necessarily. For a vehicle sold in the US, Canada or China, first look for a typing mistake. Many makers elsewhere, including most in Europe, don't use a check digit, so a genuine VIN can fail. A match isn't proof either: about 1 in 11 random VINs pass.

</details>

<details>
<summary>How is the check digit calculated?</summary>

Each letter is turned into a number, each position is multiplied by a fixed weight, and the products are added up. The remainder after dividing by 11 is the check digit, with `X` standing for 10. The US rule is 49 CFR 565.15.

</details>

<details>
<summary>Why are I, O and Q rejected?</summary>

They look too much like 1 and 0, so no VIN contains them. If you enter one, the tool suggests a corrected VIN to compare with the vehicle.

</details>

<details>
<summary>Is my VIN sent anywhere?</summary>

No. The tables are part of the page, and the decoding runs in your browser.

</details>
