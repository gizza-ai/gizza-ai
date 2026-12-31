## Examples

**Light.** `500 nm` gives:

| Quantity | Result |
|---|---|
| Frequency | 599.5849 THz |
| Photon energy | 2.479684 eV = 3.972892e-19 J |
| Energy per mole of photons | 239.2531 kJ/mol = 57.18287 kcal/mol |
| Wavenumber | 20000 cm⁻¹ |
| Region | visible light (green) |

**Light in water.** `633 nm` with a refractive index of 1.332 is 475.2252 nm long in the water. The frequency stays 473.6058 THz, and the photon energy stays 1.958676 eV.

**Sound.** `440 Hz` in dry air at 20 °C has a wavelength of 78 cm.

## Formulas

- **Frequency:** f = c / λ
- **Photon energy:** E = h × f = h × c / λ. In short, E in eV is 1239.842 / λ in nm.
- **Energy per mole:** E × N<sub>A</sub>
- **Wavenumber:** ν̃ = 1 / λ, with λ in vacuum. It is not 2π / λ, which physicists also call the wavenumber.
- **In a medium:** wavelength = λ in vacuum / n, and speed = c / n
- **Sound:** wavelength = speed of sound / frequency

The constants are exact in the SI since 2019: c = 299792458 m/s, h = 6.62607015 × 10⁻³⁴ J s, e = 1.602176634 × 10⁻¹⁹ C and N<sub>A</sub> = 6.02214076 × 10²³ per mole ([NIST CODATA](https://physics.nist.gov/cuu/Constants/)).

## What you can enter

- **Wavelength:** fm, pm, Å, nm, µm (or um), mm, cm, m, km, in, ft
- **Frequency:** Hz, kHz, MHz, GHz, THz, PHz, EHz
- **Photon energy, only for light:** meV, eV, keV, MeV, GeV, J for one photon, kJ/mol or kcal/mol for one mole of photons
- **Wavenumber, only for light:** cm⁻¹ and m⁻¹, also written `cm^-1` or `1/cm`

Enter one number above 0 with its unit. For powers of ten write `6e14` or `6 x 10^14`, with an exponent from −99 to 99. Each field takes at most 100 characters.

**Capital and small letters matter.** `mHz` is millihertz and `MHz` is megahertz, a factor of a billion. `mhz`, `mev`, `MM`, `NM` and `M` are refused because they have two readings. `ghz` is accepted, because it has only one.

**Commas and points.** `1,500 nm` is read as 1500 and `1.550 nm` as 1.55. A note below the result says so.

**Fields for the other type of wave** are not used, and a note says so: a refractive index for sound, or a speed of sound for light.

**Limits.** The frequency must be from 10⁻⁶ to 10³⁰ Hz for light and from 10⁻⁶ to 10¹³ Hz for sound.

## Light in a medium

Light is slower in water or glass. Its wavelength gets shorter there, but its frequency, photon energy and colour do not change. Enter the refractive index n, from 0.9 to 100, for the wavelength you use. Typical values are 1.0003 for air, 1.333 for water and 1.52 for window glass.

Then choose where the wavelength you entered is measured. Light is usually named by its wavelength in vacuum: "500 nm light in water" is 500 nm long in vacuum and 375 nm long in the water. The wavenumber is always that in vacuum.

## Speed of sound

Sound has no fixed speed, so the result always shows the speed that was used.

- **In air:** enter the temperature, from −60 to 100 °C. The speed is 343.2 m/s × √(T / 293.15 K), the formula of ISO 9613-1 for dry air. That is 331.3 m/s at 0 °C and 349.0 m/s at 30 °C. Humid air is up to about 0.6% faster at 30 °C.
- **In other materials:** enter the speed, from 10 to 50000 m/s, in m/s, km/s, km/h, ft/s or mph. Ultrasound machines assume 1540 m/s for soft tissue.
- **Nothing entered:** dry air at 20 °C is used, and a note says so.

## Names of the regions

All names follow table 1 of ISO 21348:2007, by wavelength in vacuum:

| Region | Wavelength |
|---|---|
| Gamma rays | 10 fm to 1 pm |
| X-rays | 1 pm to 10 nm |
| Ultraviolet | 10 to 400 nm |
| Visible light | 380 to 760 nm |
| Infrared | 760 nm to 1 mm |
| Microwaves | 1 to 15 mm, and lettered bands up to 1.33 m |
| Radio waves | 0.1 mm to 100 m |

Some ranges overlap, so a result can have two names. At 390 nm it is ultraviolet A and visible light. Other sources draw the lines elsewhere: visible light often ends at 700, 750 or 780 nm, and gamma rays are often told from X-rays by their origin.

## Limits

- Not for electrons or other particles: their de Broglie wavelength follows from their momentum.
- The refractive index is not looked up. It depends on the material, its temperature and the wavelength.
- Results are not rounded to the accuracy of your input. Do not quote more digits than you entered.

## FAQ

<details>
<summary>How do I convert nm to eV?</summary>

Divide 1239.842 by the wavelength in nm. 500 nm is 1239.842 / 500 = 2.48 eV. The other way round, divide 1239.842 by the energy in eV: 2.5 eV is 495.9 nm.

</details>

<details>
<summary>Why does sound have no photon energy?</summary>

Photons are the quanta of light and other electromagnetic waves. Sound is a vibration of matter. The energy that a sound carries depends on how loud it is, not on its wavelength alone.

</details>

<details>
<summary>Is a wavelength in air the same as in vacuum?</summary>

Almost. In air it is about 0.03% shorter. A red helium-neon laser has 632.99 nm in vacuum and 632.82 nm in air. This matters in spectroscopy, where tables often give wavelengths in air. To convert, enter the index of air, such as 1.00028, and choose where your wavelength is measured.

</details>

<details>
<summary>Can I use the velocity factor of a cable?</summary>

Yes. Enter 1 divided by it as the refractive index. A coaxial cable with a velocity factor of 0.66 has an index of 1.515. The wavelength in the medium is then the wavelength in the cable.

</details>

<details>
<summary>Can I enter the energy of a laser pulse?</summary>

No. A pulse contains many photons, and its energy says nothing about the wavelength. Enter the wavelength of the laser to get the energy of one photon. The energy of the pulse divided by that is the number of photons.

</details>

<details>
<summary>What does cm⁻¹ mean?</summary>

It is the number of waves in one centimetre, and it is common in infrared and Raman spectroscopy. It grows with the photon energy: 8065.54 cm⁻¹ is 1 eV. A Raman shift is a difference between two wavenumbers, so convert the laser line and the scattered line separately.

</details>
