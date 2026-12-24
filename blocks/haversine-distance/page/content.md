## Examples

| From | To | Distance | Initial bearing |
|---|---|---|---|
| New York `40.7128, -74.0060` | London `51.5074, -0.1278` | 5570.23 km, 3461.18 miles | 51.21° (NE) |
| Los Angeles LAX `33°57'N 118°24'W` | New York JFK `40°38'N 73°47'W` | 2145.175 nautical miles | 65.89° (ENE) |
| Paris `48.8566, 2.3522` | Berlin `52.52, 13.405` | 877.465 km | 58.18° (ENE) |
| Sydney `-33.8688, 151.2093` | Rio de Janeiro `-22.9068, -43.1729` | 13521.052 km | 164.42° (SSE) |

## What the result means

- **Distance:** the shortest way along the surface of a sphere, as the crow flies. Not a road distance, and height is ignored.
- **Initial bearing:** the direction in which you leave the first point, in degrees clockwise from true north: 0° is north, 90° east, 180° south, 270° west.
- **Final bearing:** the direction in which you arrive. It differs, because a great circle crosses the meridians at changing angles.
- **Midpoint:** the point halfway along that route.
- **From and To:** the points as they were read. Check the letters here to catch swapped numbers.

## Formula

a = sin²(Δφ ÷ 2) + cos φ₁ × cos φ₂ × sin²(Δλ ÷ 2)

distance = 2 × R × atan2(√a, √(1 − a))

initial bearing = atan2(sin Δλ × cos φ₂, cos φ₁ × sin φ₂ − sin φ₁ × cos φ₂ × cos Δλ)

φ is the latitude, λ the longitude, Δ the difference between the points, and R the radius: 6371.0088 km, the mean radius of the Earth. One mile is 1.609344 km and one nautical mile 1.852 km.

## What you can enter

- **Latitude first, then longitude.** South and west are negative, or use letters: `51.5074 N, 0.1278 W`. With letters, or the labels `lat` and `lon`, either order works. Without them, a swapped pair is only noticed if the latitude is outside -90 to 90.
- **Degrees, minutes and seconds:** `51°30'27"N 0°7'40"W` or `51 30 27 N, 0 7 40 W`. Only the last part can have decimals. Without signs or letters, as in `40 44 55, -73 59 11`, a note says that it was read this way.
- **Decimals with a dot.** `51,5074 -0,1278` is read as decimal commas, and a note says so. `51,5074,-0,1278` is refused. `52,13` is read as latitude 52 and longitude 13, with a note.
- **Square brackets:** `[51.5, -0.12]` is read as latitude, longitude, with a note, because GeoJSON has the longitude first.
- **Longitude** from -180 to 180. Values from 180 to 360 without a letter are converted, with a note.
- **Refused, with a message:** a direction on only one number, a sign together with a letter, `O` for west or east (it is west in French and east in German), exponents such as `1e-5`, and a loose dash as in `51.5 - 0.12`.
- **On the command line,** write a value that starts with a minus sign with its name: `'from=-33.8688, 151.2093'`.

## Limits

- The Earth is treated as a sphere. Compared with its real, slightly flattened shape, distances differ by up to about 0.6%, on average much less. Do not use this for surveying.
- Bearings are from true north, not from magnetic north as on a compass.
- One point per field, with at most 200 characters. Place names, addresses, map links, UTM and geohash codes are not looked up.
- Distances have 3 decimals, or 6 significant digits below 1. Bearings have 2 decimals.
- The radius can be from 1 to 100000 km.
- For the same point twice there is no bearing. Between exactly opposite points every direction is equally short, so there is no bearing or midpoint.

## FAQ

<details>
<summary>How accurate is the haversine formula?</summary>

The formula is exact for a sphere, but the Earth is slightly flattened. New York to London is 5570.23 km here and 5585.23 km on the WGS 84 ellipsoid, a difference of 0.27%. The largest differences are about 0.6%.

</details>

<details>
<summary>Why does another calculator give a slightly different distance?</summary>

Usually because of the radius. Many use 6371 km, some 6372.8 or 6378.137 km (the radius at the equator). Enter the same radius to compare. Others calculate with an ellipsoid instead of a sphere.

</details>

<details>
<summary>Why is the bearing from New York to London northeast, although London is not much further north?</summary>

The shortest way curves toward the pole. It leaves New York at 51.21° and arrives in London at 108.33°. On most flat maps that looks like a detour, on a globe it is a straight line.

</details>

<details>
<summary>How do I get the bearing for the way back?</summary>

Swap the two points. It is the final bearing plus or minus 180°: London to New York starts at 288.33°, not at 51.21° + 180°.

</details>

<details>
<summary>How far is one degree of latitude or longitude?</summary>

One degree of latitude is about 111.2 km (69.1 miles) everywhere. One degree of longitude is as long only at the equator. At 60° north or south it is about half, 55.6 km.

</details>

<details>
<summary>Can I use it for the Moon or Mars?</summary>

Yes, change the radius: about 1737.4 km for the Moon and 3389.5 km for Mars.

</details>
