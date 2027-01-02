## About this tool

A geohash is a short text for a small rectangle on the Earth. Each further character divides the rectangle into 32 smaller ones, so the start of a geohash is the geohash of a larger area around it. Databases and map software use it to group and find places. This converter works in both directions, for one place or for a list of up to 5000.

### Worked example

`57.64911, 10.40744` with 11 characters gives `u4pruydqqvj`. To find the first character, halve the ranges in turn, longitude first, and write 1 for the upper half and 0 for the lower half:

| Step | Range halved | Value | Bit |
| --- | --- | --- | --- |
| 1 | Longitude -180 to 180 | 10.4 is above 0 | 1 |
| 2 | Latitude -90 to 90 | 57.6 is above 0 | 1 |
| 3 | Longitude 0 to 180 | 10.4 is below 90 | 0 |
| 4 | Latitude 0 to 90 | 57.6 is above 45 | 1 |
| 5 | Longitude 0 to 90 | 10.4 is below 45 | 0 |

`11010` is 26, and character 26 of `0123456789bcdefghjkmnpqrstuvwxyz`, counted from 0, is `u`. The next five bits give the `4`, and so on.

### Decoding gives a cell, not a point

`ezs42` stands for every place in this cell:

| | Latitude | Longitude |
| --- | --- | --- |
| South-west corner | 42.5830078125 | -5.625 |
| Center | 42.605 | -5.603 |
| North-east corner | 42.626953125 | -5.5810546875 |

The center is rounded to the decimals that the size of the cell justifies. The corners are exact for geohashes of up to 5 characters, and rounded up to 10 decimals for longer ones. The error of the center is half the height and half the width of the cell.

### Length and size

| Characters | Width × height at the equator |
| --- | --- |
| 1 | 5000 × 5000 km |
| 2 | 1250 × 625 km |
| 3 | 157 × 156 km |
| 4 | 39 × 19 km |
| 5 | 4.9 × 4.9 km |
| 6 | 1.2 × 0.6 km |
| 7 | 153 × 152 m |
| 8 | 38 × 19 m |
| 9 | 4.8 × 4.7 m |
| 10 | 119 × 59 cm |
| 11 | 15 × 15 cm |
| 12 | 37 × 19 mm |

Away from the equator cells get narrower from east to west. The result shows the size at the place, calculated on the WGS84 ellipsoid to three digits. The width is that at the center of the cell. The length only applies to coordinates; a geohash that you enter keeps its own.

### What you can enter

- **Coordinates:** latitude first, then longitude, as `57.64911, 10.40744` or `57°38'57"N 10°24'27"E`. South and west are negative. With N, S, E and W, or with the labels lat and lon, the order does not matter.
- **Longitude first:** choose that order for numbers from GeoJSON or WKT, and paste only the numbers. A first line `lat,lon` or `lon,lat` sets the order too. A wrong order is only noticed if the latitude is then outside -90 to 90, so check "Coordinates read as".
- **Geohashes:** 1 to 12 characters, upper or lower case. Several on one line can be separated by spaces or commas.
- **Unclear input:** `52 13` is read as a latitude and a longitude, and a single `52` or `51n` as a geohash. A note says so.
- **Longitudes** beyond 180, up to 360, are taken around the globe, with a note.
- **Limits:** 5000 places and 500000 bytes, and 200 characters for one pair of coordinates. With neighbors or children, a list can have 500 places. An entry that cannot be read is listed with the reason; the others are converted.

A list gives a table with commas that you can paste into a spreadsheet.

## FAQ

<details>
<summary>Is the order latitude, longitude or longitude, latitude?</summary>

It depends on the source. Most maps and phones show the latitude first. GeoJSON and many programming libraries use x, y, so the longitude comes first. This tool reads the latitude first unless you change the order.

</details>

<details>
<summary>Why do two places close together have different geohashes?</summary>

Because a line between two large cells can run between them. The equator, the meridian of Greenwich and the 180° meridian are such lines. `ezzz` and `gbpb` lie side by side in the west of France and share no first character. If you look for places near a point by the start of the geohash, search the 8 neighbors as well.

</details>

<details>
<summary>Why are a, i, l and o not allowed?</summary>

Geohashes use the ten digits and 22 letters. These four are left out, which avoids confusion such as `l` with `1` and `o` with `0`. If your geohash has one of them, it was probably misread, or it is another kind of code.

</details>

<details>
<summary>Which geohash does a point on an edge get?</summary>

That of the cell north and east of it. So `0, 0` begins with `s`. The north pole is in the cell just south of it. Longitude 180 is the same line as -180 and belongs to the cell east of it, though some programs give the cell west of it. Neighbors continue across that line, but there are none beyond the poles.

</details>

<details>
<summary>How many characters do I need?</summary>

Nine characters are about 5 m, which suits a position from a phone. Seven are about 150 m, and five are about 5 km. A longer geohash is not more accurate than the coordinates that you start with.

</details>

<details>
<summary>Does it also read geohash-36, H3, S2 or quadkeys?</summary>

No. Those are other systems with other codes. This tool does not fill a shape with cells and does not look up names or addresses either.

</details>
