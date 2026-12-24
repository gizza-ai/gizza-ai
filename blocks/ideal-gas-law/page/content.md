## Examples

| You want | Pressure | Volume | Amount | Temperature | Molar mass | Result |
|---|---|---|---|---|---|---|
| The volume | `1 atm` | | `1 mol` | `0 °C` | | 22.414 L |
| The pressure | | `10 L` | `5 g` | `25 °C` | `O2` | 38.7361 kPa |
| The amount | `32 psig` | `0.4 ft3` | | `70 °F` | `air` | 1.49051 mol (43.1718 g) |
| The temperature | `150 kPa` | `8 L` | `0.5 mol` | | | 288.654 K |
| The molar mass | `0.984 atm` | `1.00 L` | `1.56 g` | `50 °C` | | 42.0389 g/mol |
| The density | `1 atm` | `1 L` | | `20 °C` | `CO2` | 1.82951 g/L |

Leave the field you want to calculate empty, or write `solve` in it. The result is also shown in other common units.

## Formulas

The ideal gas law is **P × V = n × R × T**, with the absolute pressure P, the volume V, the amount n in moles, the absolute temperature T and the gas constant R.

- **Pressure:** P = n × R × T ÷ V
- **Volume:** V = n × R × T ÷ P
- **Amount:** n = P × V ÷ (R × T)
- **Temperature:** T = P × V ÷ (n × R)
- **Molar mass** from a mass m: M = m × R × T ÷ (P × V)
- **Density:** m ÷ V = P × M ÷ (R × T)

R is 8.314462618 J/(mol·K), which is the same number in L·kPa/(mol·K). In other units it is 0.0820574 L·atm/(mol·K), 0.0831446 L·bar/(mol·K) or 62.3636 L·Torr/(mol·K).

**Worked example:** 5 g of oxygen in a 10 L bottle at 25 °C. The molar mass of O2 is 31.998 g/mol, so n = 5 ÷ 31.998 = 0.15626 mol. The temperature is 25 + 273.15 = 298.15 K. The pressure is 0.15626 × 8.314462618 × 298.15 ÷ 10 = 38.7361 kPa, or 0.382296 atm.

## What you can enter

- **Numbers:** a dot for decimals, also `1.5e-3` or `5 x 10^-3`. `1,500` is refused, because it could be 1500 or 1.5. `12,5` is read as 12.5, and a note says so. No fractions, ranges, or spaces inside a number.
- **Pressure:** Pa, hPa, kPa, MPa, GPa, bar, mbar, atm, mmHg, Torr, inHg, psi, cmH2O, inH2O, kgf/cm2, lbf/ft2 and similar.
- **Volume:** L, mL, µL, nL, dL, cL, hL, kL, m3, dm3, cm3, mm3, ft3, in3, yd3, US gal or UK gal.
- **Amount:** mol, mmol, µmol, nmol, pmol, kmol, lbmol or molecules. Or a mass in g, mg, µg, ng, kg, t or lb, together with the molar mass.
- **Temperature:** K, °C, °F, °R (Rankine) or mK. You can leave out the ° sign.
- **Molar mass:** a number in g/mol, a number with kg/mol, kg/kmol, lb/lbmol or Da, a formula such as `CO2`, `air`, or a common name such as `oxygen`, `helium`, `methane` or `propane`.

### What is refused, and why

- **A pressure, volume or temperature without a unit.** 25 could be °C, K or °F, and 1 could be atm or bar. An amount without a unit is read as mol, with a note, but is refused if a molar mass is given, because it could be grams.
- **Wrong capitals where they matter:** `5 mpa` could be MPa or mPa. `5 ML` and `5 Mg` are refused too. `kpa` or `ATM` are fine.
- **Gallons** without US or UK, and `at`, which could be atm or the technical atmosphere.
- **Standard volumes** such as scf or Nm3. They are amounts of gas, not volumes at your pressure and temperature.
- **Single atoms** such as `O` or `N` as the gas. Oxygen gas is `O2`, nitrogen gas is `N2`.
- **`STP`.** It has two definitions, so enter the pressure and temperature.

## Limits

- The law describes an ideal gas. A note appears below 5 L per mole, which is about 5 atm at room temperature, because real gases can differ by 1% or much more there. Gases close to condensing, such as steam at 100 °C, differ too, without a note.
- The tool does not check if a substance is a gas at the pressure and temperature you enter.
- Values must be above 0, from 1e-24 to 1e15 in kPa, L, mol, K, g or g/mol, with at most 100 characters per field. The temperature must be above absolute zero, -273.15 °C.
- Results have 6 significant digits.

## FAQ

<details>
<summary>Do I enter gauge pressure or absolute pressure?</summary>

The gas law needs the absolute pressure. Gauges on tires and tanks show the pressure above that of the air. Write such a value with a g, as in `32 psig` or `2 barg`; 1 atm is then added. Plain `psi` is read as absolute pressure, and a note reminds you.

</details>

<details>
<summary>Is the volume of one mole at STP 22.4 L or 22.7 L?</summary>

Both, because there are two definitions. At 0 °C and 1 atm it is 22.414 L. Since 1982, IUPAC defines STP with 1 bar instead, which gives 22.711 L. Many textbooks still use 1 atm, so check which one yours means.

</details>

<details>
<summary>Why does the temperature have to be in kelvin?</summary>

The law needs a temperature that starts at absolute zero: twice the kelvin value gives twice the pressure, but 20 °C is not twice as hot as 10 °C. Here you can enter °C or °F, and the tool converts them.

</details>

<details>
<summary>How do I calculate the density of a gas?</summary>

Enter the pressure, the temperature and the molar mass, write `1 L` as the volume and leave the amount empty. The result lists the density in g/L, which is the same number in kg/m³.

</details>

<details>
<summary>How do I compare a gas before and after a change?</summary>

Calculate in two steps. First leave the amount empty and enter the first state. Then enter that amount with the known values of the second state. If the amount stays the same, this is the combined gas law, P₁V₁ ÷ T₁ = P₂V₂ ÷ T₂.

</details>

<details>
<summary>Why is my result slightly different from my textbook?</summary>

Books often round R to 8.314 or 0.0821, and 0 °C to 273 K. This tool uses R = 8.314462618 J/(mol·K) and 273.15 K.

</details>
