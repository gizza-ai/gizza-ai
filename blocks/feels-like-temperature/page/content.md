## How to use it

1. Write the air temperature with its unit: `90 °F`, `32 C`. A number alone is an error, because 30 can be a hot day or a freezing one.
2. For heat index, humidex and dew point, add the relative humidity, such as `70%`. If your weather report gives the dew point instead, use that field instead. One of the two is enough.
3. For wind chill, add the wind speed with its unit: `15 mph`, `25 km/h`, `7 m/s` or `14 knots`.

The first line of the result names the index that applies. Below it is every index with its value, or the reason why it is not defined.

## Which index for which weather

| Index | Needs | Defined for | From |
|---|---|---|---|
| Heat index | Temperature and humidity | Air above 40 °F (4.4 °C), heat index up to 137 °F (58.3 °C) | US National Weather Service |
| Humidex | Temperature and dew point | Air of 20 °C (68 °F) or above, humidex at least 1 above the temperature and up to 58 | Environment Canada |
| Wind chill | Temperature and wind | Air from -50 to 10 °C (-58 to 50 °F), wind above 3 mph (4.8 km/h) and below 110 mph (177 km/h) | Both |
| Dew point | Temperature and humidity | Air and dew point from -40 to 50 °C (-40 to 122 °F) | Magnus formula |

For a temperature in °C at 0 °C or below, lighter wind also works: Environment Canada has a separate formula for wind below 5 km/h.

The heat index and the humidex stop at the highest value in the chart or table of the agency. Above that the formulas still give numbers, but no agency stands behind them.

## The formulas

- **Heat index:** the algorithm of the US National Weather Service. It uses a simple formula while that gives less than 80 °F. Above that it uses the Rothfusz regression (Technical Attachment SR 90-23), with the adjustments for very dry and very humid air.
- **Wind chill:** the index of 2001. In °F and mph it is 35.74 + 0.6215 T − 35.75 V^0.16 + 0.4275 T V^0.16. In °C and km/h it is 13.12 + 0.6215 T − 11.37 V^0.16 + 0.3965 T V^0.16. The tool uses the one that matches the unit of your temperature, and names it in the result.
- **Dew point:** the Magnus formula with the constants 17.625 and 243.04 °C of Alduchov and Eskridge (1996).
- **Humidex:** T + 0.5555 (e − 10), by Masterton and Richardson (1979), where e is the vapour pressure in hPa at the dew point.

## Worked example

The air is 30 °C and the dew point is 15 °C.

1. Dew point in kelvins: 15 + 273.15 = 288.15.
2. Vapour pressure: 6.11 × exp(5417.7530 × (1/273.15 − 1/288.15)) = 17.16 hPa.
3. Humidex: 30 + 0.5555 × (17.16 − 10) = 34.0.

Environment Canada calls 30 to 39 "Some discomfort".

## Limits

- Temperatures from -130 to 140 °F (-90 to 60 °C), wind up to 500 km/h (310 mph), one value per field, at most 60 characters.
- Humidity from 0 to 100 percent. A number above 0 and up to 1 needs the percent sign, because `0.7` can mean 0.7% or 70%.
- The dew point cannot be above the air temperature.
- If you fill in both humidity and dew point, they must agree within 4 percentage points of humidity, which allows for rounding. The results are then calculated from the humidity.
- Results have one decimal, but the heat index formula itself is only accurate to about 1.3 °F.
- The NWS heat index chart covers 80 to 110 °F. Above 110 °F the heat index is an extrapolation, and the result says so.
- Heat index values are for shade and light wind. Wind chill uses the wind at 10 m (33 ft), as in weather reports.
- The dew point is for liquid water, also below freezing. It is not the frost point.
- WBGT and UTCI are not included, and there is no health advice. The category is the agency's own name for the level, for the value rounded to a whole degree.

## FAQ

<details>
<summary>Why does my weather app show another number?</summary>

"Feels like" is not one formula. Many apps mix temperature, humidity, wind and sometimes sunshine in their own way. This tool shows the published indices by name, so you can compare them with a chart of the same index.

</details>

<details>
<summary>Why is there no wind chill at 60 °F?</summary>

The index was made for cold weather. The US National Weather Service defines it at 50 °F (10 °C) and below, with wind above 3 mph. Environment Canada gives it only at 0 °C and below. Outside the range the formula still returns a number, but it has no meaning.

</details>

<details>
<summary>Why is the result a degree off from a printed chart?</summary>

Charts are rounded to whole degrees, and the humidity steps are coarse. The NWS heat index chart also leaves out the adjustment for humidity above 85%: at 80 °F and 100% the chart has 87 °F and the full algorithm gives 89.3 °F.

</details>

<details>
<summary>What is the difference between heat index and humidex?</summary>

Both combine temperature and humidity, but with different formulas, so they are not interchangeable. At 90 °F and 70% humidity the heat index is 105.9 °F (41.1 °C) and the humidex is 45.8. The humidex has no unit, but it is meant to be compared with °C.

</details>

<details>
<summary>Can the heat index be lower than the air temperature?</summary>

Yes. In dry air sweat evaporates faster and cools you more. At 100 °F with 15% humidity the heat index is 95.9 °F.

</details>
