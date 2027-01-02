## How to use it

- **To decode**, paste the encoded polyline and choose how the points are written: lines, CSV, GeoJSON or a GPX track.
- **To encode**, paste coordinates, one point per line, or a GeoJSON LineString.

The tool sees which of the two you mean: coordinates have digits, and an encoded polyline never does. The result also has the number of points, the length and the bounding box.

## Worked example

The string ``_p~iF~ps|U_ulLnnqC_mqNvxq`@`` is the example in Google's description of the format. It holds three points:

| Part | Latitude | Longitude |
|---|---|---|
| `_p~iF~ps\|U` | 38.5 | -120.2 |
| `_ulLnnqC` | 40.7 | -120.95 |
| ``_mqNvxq`@`` | 43.252 | -126.453 |

The first point is stored as it is, and each later one as the difference from the point before: `_ulL` is +2.2 degrees. A coordinate is multiplied by 100,000, rounded (halves away from zero) and written in groups of 5 bits, one character each. Differences are taken after rounding, so errors do not add up.

## Precision 5 or 6

Google Maps uses 5 decimals, about 1 meter. OSRM and Valhalla can use 6 (`polyline6`). The string does not say which one it has, and the wrong choice moves the route:

- **Data with 6 decimals, read as 5:** every coordinate is 10 times too large. Most of them are then not on Earth, and the tool tells you to choose 6. Close to the equator and Greenwich (within 9° of latitude and 18° of longitude), this cannot be noticed.
- **Data with 5 decimals, read as 6:** the route lands near 0, 0 in the Atlantic Ocean. A note shows where it would start with precision 5.

## Doubled backslashes

Encoded polylines often contain a backslash. In JSON and source code it is written twice, and a string copied from there decodes to a wrong route that can still look right. If all backslashes come in pairs, this tool reads each pair as one and says so, unless only the string as it is makes a valid polyline. If both readings are valid, the note shows where the other one would start and end. Choose "Keep as they are" if your string really has two in a row.

## Coordinates you can enter

- Lines such as `38.5, -120.2`, `38.5 -120.2` or `38.5 N, 120.2 W`, latitude first. Choose "Longitude, latitude" if yours are the other way round.
- Pairs in brackets: `(38.5, -120.2), (40.7, -120.95)`, or with `|` between them: `38.5,-120.2|40.7,-120.95`.
- A table with a heading that names the `lat` and `lon` columns, in any order. Other columns are left out.
- A list of `{"lat": 38.5, "lng": -120.2}`.
- GeoJSON with exactly one LineString. GeoJSON has the longitude first, and the tool takes that into account. Elevations are left out.

A decimal comma works if a semicolon or tab separates the two values: `38,5; -120,2`. But `51,5` is latitude 51 and longitude 5, with a note.

## Limits

- At most 100,000 points and 5,000,000 bytes.
- Browsers take long to show a text field with more than about 20,000 lines. For a longer list, put `|` between the points instead of a new line, or use GeoJSON on one line.
- One polyline at a time.
- No degrees with minutes, KML or WKT, and no HERE flexible polylines or other formats with elevations.
- The length is the sum of the great-circle distances between the points (haversine formula, Earth radius 6371.0088 km). It is as detailed as the polyline, so it can be a little shorter than the road.

## FAQ

<details>
<summary>Where do I find the encoded polyline in an API response?</summary>

In Google's Directions API it is `overview_polyline.points`, and in the Routes API `polyline.encodedPolyline`. OSRM has it in `geometry` and Valhalla in `shape`, which has 6 decimals. Paste only the text between the quotes, not the whole response.

</details>

<details>
<summary>Why is my decoded route in the wrong place?</summary>

Usually the precision is wrong, or backslashes were doubled or lost when the string was copied. If a part of the string is missing, all points after it are wrong too, because each point depends on the one before.

</details>

<details>
<summary>Why are the coordinates not exactly the ones I encoded?</summary>

The format keeps 5 or 6 decimals. With 5, a point moves by at most about 0.8 meters.

</details>

<details>
<summary>How do I put the polyline in my code?</summary>

If the polyline has a backslash, use the button "Copy for source code", which doubles each one. Most languages need this in a normal string.

</details>

<details>
<summary>Can I convert a polyline to GPX for my GPS device?</summary>

Yes. Choose "GPX track" and download the file. It has the positions only, because a polyline has no times or elevations.

</details>
