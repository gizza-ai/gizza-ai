## What to enter

Write numbers with their units, and end with `in` or `to` and the unit you want.

| Expression | Result |
|---|---|
| `5 km + 3 mi in m` | 9828.032 m |
| `60 mph * 2.5 h` | 150 mi |
| `1 kWh / 230 V in Ah` | 4.34782608696 Ah |
| `5 ft 3 in in cm` | 160.02 cm |
| `80 kg / (1.75 m)^2` | 26.1224489796 kg/m^2 |
| `sqrt(2 * 9.81 m/s^2 * 10 m) in km/h` | 50.4257077293 km/h |
| `30 mpg in L/100 km` | 7.84048611111 L/(100 km) |
| `1.75 m in ft + in` | 5 ft 8.89763779528 in |
| `25 degC in degF` | 77 °F |

Under the result you see how the expression was read, with brackets, the size of every unit, and a note wherever a second reading was possible. `=` means that the result is exact, `≈` that it is rounded.

Without a target the result keeps your units if they combine to one, as in 60 mph × 2.5 h = 150 mi. If not, it is in N, Pa, J, W, C, V, F, Ω, S, Wb, T, H, lm or lx, or in an SI base unit such as A or kg, if one of them fits: 100 W / 12 V = 8.33 A. Otherwise it stays in your units, as in 50 km/h, or is in SI base units if these are more than four. `in SI` always gives SI units.

### Example

A 1 kWh battery at 230 V: a watt is a volt times an ampere, so kWh / V is kiloampere-hours. 1000 Wh / 230 V = **4.348 Ah**. If you add km and kg instead, there is no result: the message names both dimensions, length and mass.

## How your input is read

- **A number and the units after it belong together.** `10 m / 2 s` is 10 m / (2 s).
- **Fractions.** `1/2 m` is half a metre. `1 / 2 m` with spaces, or `1/2m`, could also mean 1/(2 m), and is refused. The same goes for `1/2 pi`, which is half of pi.
- **Dividing by a compound unit.** `100 km / 50 km/h` divides by the speed and gives 2 h. The spaces show what belongs together. `100 km/50 km/h` needs brackets.
- **`J/kg*K`** is (J/kg)·K, from left to right. Write `J/(kg*K)`. `W/m^2 K` is W/(m²·K).
- **The word in** is the inch after a number and the conversion after a unit: `5 in in cm`. `5 in cm` is 5 inches in cm.
- **`5 ft 3 in`** is a sum, from the larger to the smaller unit. `5' 3"` works too. `2 1/2 ft` is 2.5 ft.
- **Numbers.** Write decimals with a point. `1,500` is 1500, and `1,5` is refused.
- **Upper and lower case matter.** mW is a milliwatt and MW a megawatt, m is the metre and M is refused, s is the second and S the siemens. `KM` can only be km, so it is accepted with a note.
- **Operators** are `+ - * / ^`, `per` and brackets. Functions are `sqrt`, `cbrt`, `abs`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `exp`, `ln` and `log10`. Angles need a unit: `sin(30 deg)`.

## Units

SI prefixes from quecto to quetta work with the SI units (`km`, `µF` or `uF`, `GPa`), and binary prefixes with bit and byte (`MiB`). Full English names work as well: `kilometres`, `square feet`, `cubic inches`.

| Quantity | Units |
|---|---|
| Length | m, in, ft, survey foot, yd, mi, nmi (nautical mile), mil, micron, angstrom, fathom, rod, chain, furlong, point, pica, au, ly, pc |
| Mass | g, t (tonne), lb, oz, ozt (troy ounce), dwt, gr (grain), ct (carat), stone, slug, short ton, long ton, short cwt, long cwt, Da |
| Time | s, min, h, d, wk, fortnight, month, yr |
| Area and volume | m^2, are, ha, acre, barn; m^3, L, cc, bbl; gal, qt, pt, gill, fl oz, bu, pk (US or imp); cup, tbsp, tsp (US or metric) |
| Speed and flow | km/h or kph, mph, kn (knot), fps, c; gpm, cfm |
| Force and pressure | N, lbf, ozf, kgf, gf, tonf, kip, pdl, dyn; Pa, bar, psi, ksi, psf, atm, Torr, mmHg, cmHg, inHg, mmH2O, cmH2O, inH2O, ftH2O |
| Energy and power | J, Wh, eV, cal, Cal, Btu, MMBtu, therm, erg, ft-lb, in-lb, Nm, ton TNT; W, VA, var, hp, PS (metric horsepower), TR |
| Electricity | A, C, Ah, V, ohm or Ω, S, F, H, Wb, T, G, Mx, Oe |
| Temperature | K, degC, degF, degR; differences: delta_degC, delta_degF |
| Angle and rotation | rad, sr, deg or °, arcmin, arcsec, gon, turn; Hz, rpm, rps |
| Light, radiation, chemistry | cd, lm, lx, fc; Bq, Ci, Gy, Sv, rem; mol, kat |
| Data | bit or b, B (byte), bps, Bps |
| Fuel, viscosity, ratios | mpg (US or imp), L/100 km; P, St; %, ‰, ppm, ppb |

### Units with more than one size

- **Gallon, quart, pint, gill, fluid ounce, bushel, peck, mpg and gpm** follow the setting, US or imperial. Write `imp gal` or `US gal` to mix them. Cups and spoons are US sizes, or metric with `metric cup`. With the imperial setting they need `US` or `metric`.
- **Ton** is refused: write `short ton` (2000 lb), `long ton` (2240 lb) or `tonne` (1000 kg). `cwt` and `kt` are refused too.
- **lb, oz and kg** are masses, **lbf, ozf and kgf** forces. `ft lb` is a length times a mass; `ft-lb` is the energy ft·lbf. **oz** is a mass, and **fl oz** a volume.
- **A year** is 365.25 days, a month 30.4375 days. **cal** is 4.184 J, **Btu** the International Table Btu, **therm** the US therm, **hp** the mechanical horsepower. The foot is the international foot of 0.3048 m, also in the acre. The older US foot of 1200/3937 m is the `survey foot`.

## Limits

- An expression can have 2,000 characters, and 40 levels of brackets, `^` and signs inside each other, a target unit 200 characters.
- You can choose 1 to 30 significant digits. The automatic setting shows 12, whole numbers of up to 21 digits in full, and rounds a number below 1e15 to a whole number at most, never to tens or hundreds. Roots and functions are calculated with several hundred digits. If large terms cancel and no digit is certain, there is an error.
- Currencies, decibels, pH, gauge pressure and variables are not supported.
- Do not rely on this page alone where a wrong result could harm someone.

## FAQ

<details>
<summary>Why can I not add 20 °C and 5 °C?</summary>

The Celsius scale does not start at zero heat, so the sum has no clear meaning: 20 °C is 293.15 K, and 5 °C is 278.15 K. If you want to know how warm it is after a rise of 5 degrees, write `293.15 K + 5 delta_degC in degC`, which is 25 °C. In compound units such as `J/(g*degC)` a degree is a difference, and works as you expect.

</details>

<details>
<summary>Where do the conversion factors come from?</summary>

They are the definitions in NIST Special Publication 811, appendix B, and in the SI Brochure: an inch is 25.4 mm, a pound 0.45359237 kg, a US gallon 231 cubic inches. The tool calculates with fractions, so 0.1 m + 0.2 m is exactly 0.3 m. Only the dalton is a measured value.

</details>

<details>
<summary>Why does 50 ft lb in N m give an error?</summary>

lb is the pound as a mass, so ft lb is not a torque. Torque needs a force: write `50 ft*lbf in N*m` or `50 ft-lb in N*m`, which is 67.79 N·m.

</details>

<details>
<summary>Is 60 rpm the same as 1 Hz?</summary>

One turn per second is one cycle per second, so `60 rpm in Hz` gives 1 Hz, with a note. In radians it is 6.283 rad/s. Because both numbers belong to the same motion, a conversion between Hz and rad/s is refused: write `50 Hz * 1 turn in rad/s`.

</details>

<details>
<summary>How do I convert fuel consumption?</summary>

`30 mpg in L/100 km` gives 7.84 L/100 km, and `8 L/100 km in mpg` gives 29.4 US mpg. One is distance per volume and the other volume per distance, so the tool takes the reciprocal and says so. For imperial gallons change the setting, or write `imp mpg`.

</details>
