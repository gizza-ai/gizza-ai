## About this tool

A Plus Code, or Open Location Code, is a short name for a small rectangle on the Earth. It is calculated from latitude and longitude, so a place without a street address has one too. This converter works in both directions and follows Google's Open Location Code specification. It calculates with whole numbers, so a point exactly on the edge of a cell belongs to the cell north or east of it, as specified. Libraries that calculate with rounded numbers sometimes give the neighboring cell for such a point.

### Worked example

`47.3656, 8.5248` gives `8FVC9G8F+6W`. Decoding `8FVC9G8F+6W` gives a cell, not a point:

| | Latitude | Longitude |
| --- | --- | --- |
| South-west corner | 47.3655 | 8.52475 |
| Center | 47.3655625 | 8.5248125 |
| North-east corner | 47.365625 | 8.524875 |

Use the center as the coordinates of the code. It is not exactly the point you started with, but it lies in the same cell. Corners are exact up to 12 digits and rounded to 10 decimals beyond that.

### Short codes

Maps often show a code such as `9G8F+6W Zürich`. The first four digits are missing, and the town says where to look. `9G8F+6W` alone repeats every degree, so this tool asks for a point nearby. Enter the coordinates of the town, for example `47.37, 8.54`. Place names are not looked up, and a name next to the code is ignored.

The nearest match is the right one only if your point is close enough to the place, in latitude and in longitude:

| Missing digits | Example | Point must be within |
| --- | --- | --- |
| 2 | VC9G8F+6W | 10° |
| 4 | 9G8F+6W | 0.5° (about 56 km) |
| 6 | 8F+6W | 0.025° (about 2.8 km) |
| 8 | +6WG | 0.00125° (about 139 m) |

To make short codes, enter coordinates or a full code together with a point nearby. The point must be within 0.3° of the center, and the code needs at least 8 digits.

### Length and size

| Digits | Cell at the equator |
| --- | --- |
| 2 | 2226 km |
| 4 | 111 km |
| 6 | 5.6 km |
| 8 | 278 m |
| 10 | 13.9 m |
| 11 | 2.8 × 3.5 m |
| 12 | 56 × 87 cm |
| 13 | 11 × 22 cm |
| 14 | 2 × 5 cm |
| 15 | 4 × 14 mm |

The first ten digits are five pairs, one digit for latitude and one for longitude. Each further digit divides the cell into 5 rows and 4 columns. Lengths of 3, 5, 7 and 9 do not exist. Away from the equator, cells get narrower from east to west; the result shows the approximate size at the place. The length only applies to coordinates; a code that you enter keeps its own.

### What you can enter

- **Coordinates:** latitude first, then longitude, as `47.3656, 8.5248` or `47°21'56.0"N 8°31'29.3"E`. South and west are negative, or use the letters. If the order is swapped, you get an error only when the latitude is outside -90 to 90, so check the line "Coordinates read as".
- **Longitudes** beyond 180, up to 360, are taken around the globe, with a note.
- **Codes:** full (`8FVC9G8F+6W`), with padding (`8FVC0000+`), short, or a plus.codes link. Upper and lower case are the same. The plus sign is required.
- One place at a time, at most 200 characters per field. A code and decimal coordinates together in one field are an error.

## FAQ

<details>
<summary>Why does my short code need a point nearby?</summary>

A short code leaves out the digits that name the region. `9G8F+6W` exists once in every square of one degree, so it stands for thousands of places. The tool does not guess which one you mean.

</details>

<details>
<summary>Why are some letters and 0 or 1 not allowed?</summary>

Codes only use `2` to `9` and `C F G H J M P Q R V W X`. Characters that look alike, such as O and 0 or I and 1, are left out, and so are the vowels, so that codes do not spell words. `0` only fills up a short length before the plus sign, as in `8FVC0000+`.

</details>

<details>
<summary>How precise is a Plus Code?</summary>

The usual code with 10 digits is a cell of about 14 × 14 m at the equator, and narrower elsewhere. One more digit makes it about 3 m. A longer code is not more accurate than the coordinates you start with: a phone's GPS is often off by several meters.

</details>

<details>
<summary>What happens at the poles and at 180 degrees?</summary>

The North Pole, latitude 90, belongs to the cell just south of it. Longitude 180 and -180 are the same line and give the same code.

</details>

<details>
<summary>Do the coordinates leave my browser?</summary>

No. The code is calculated on this page. The result has a plus.codes link as text; if you open it, the site receives the code and so the location.

</details>
