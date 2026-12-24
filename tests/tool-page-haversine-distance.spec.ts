import { test, expect, fillLarge } from './fixtures';

const url = '/tools/haversine-distance/';
const out = '#tool-output';

// The npm package geodesy 2.4.0 (movable-type.co.uk) with a radius of 6371.0088 km:
// 5570.229874 km, 3461.180378 miles, 3007.683517 nmi, 51.212617°, 108.329702°,
// midpoint 52.368440, -41.290307.
test('haversine-distance: exact result and units', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-from', '40.7128, -74.0060');
  await expect(result).toHaveText('');
  await page.fill('#in-to', '51.5074, -0.1278');
  await expect(result).toContainText('Distance: 5570.23 km', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Distance: 5570.23 km',
      'Initial bearing: 51.21° (NE)',
      'Final bearing: 108.33° (ESE)',
      '',
      'Also: 3461.18 miles, 3007.684 nautical miles',
      'Midpoint: 52.36844° N, 41.290307° W',
      '',
      'From: 40.7128° N, 74.006° W',
      'To: 51.5074° N, 0.1278° W',
    ].join('\n'),
  );
  // The same distance in the other units: 5570229.874 m ÷ 0.3048 = 18275032.394 ft
  for (const [unit, text] of [
    ['mi', 'Distance: 3461.18 miles'],
    ['nmi', 'Distance: 3007.684 nautical miles'],
    ['m', 'Distance: 5570229.874 m'],
    ['ft', 'Distance: 18275032.394 ft'],
    ['km', 'Distance: 5570.23 km'],
  ]) {
    await page.selectOption('#in-unit', unit);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

// https://rosettacode.org/wiki/Haversine_formula: 2887.25995 km with a radius of 6372.8 km.
test('haversine-distance: deep link with a radius', async ({ page }) => {
  const query = new URLSearchParams({ from: '36.12, -86.67', to: '33.94, -118.40', unit: 'km', radius_km: '6372.8' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Distance: 2887.26 km', { timeout: 15000 });
  await page.fill('#in-radius_km', '0');
  await expect(page.locator(out)).toContainText('from 1 to 100000');
  // Empty is the Earth. geodesy 2.4.0 with 6371 km gives 2886.444443 km, times 6371.0088 / 6371.
  await page.fill('#in-radius_km', '');
  await expect(page.locator(out)).toContainText('Distance: 2886.448 km');
});

test('haversine-distance: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool haversine-distance "40.7128, -74.0060"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Distance: 5570.23 km', { timeout: 15000 });
});

// Expected values from geodesy 2.4.0, radius 6371.0088 km.
test('haversine-distance: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, texts] of [
    ['New York to London in miles', ['Distance: 3461.18 miles']],
    ['LAX to JFK in nautical miles', ['Distance: 2145.175 nautical miles', 'Initial bearing: 65.89° (ENE)', 'From: 33.95° N, 118.4° W']],
    ['Sydney to Rio de Janeiro', ['Distance: 13521.052 km', 'Initial bearing: 164.42° (SSE)', 'Final bearing: 14.01° (NNE)']],
    ['Across the 180° meridian', ['Distance: 111.195 km', 'Initial bearing: 90° (E)', 'Midpoint: 0°, 180° E']],
  ] as [string, string[]][]) {
    await page.getByRole('button', { name, exact: true }).click();
    for (const text of texts) await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('haversine-distance: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-to', '1.5, 1.5');
  for (const [value, text] of [
    ['51,5074 -0,1278', 'read as decimal commas'],
    ['51,5074,-0,1278', 'has 4 coordinates'],
    ['52,13', 'latitude 52 and longitude 13'],
    ['-122.4194, 37.7749', 'longitude is first'],
    ['[51.5, -0.12]', 'GeoJSON has the longitude first'],
    ['48.85 N, 2.35 O', 'west in French'],
    ['51.5 N, 0.12', 'only one number'],
    ['51.5 - 0.12', 'sign or a separator'],
    ['40 44 55, -73 59 11', 'not as several points'],
    ['0, 285.994', '0 to 360 scale'],
    ['51°30′27″N 0°7′40″W', 'From: 51.5075° N, 0.127778° W'],
    ['London', 'not looked up'],
    ['é😀', 'not looked up'],
    ['1.5, 1.5', 'the same'],
    ['-1.5, -178.5', 'exactly opposite'],
    ['90, 0', 'North Pole'],
  ]) {
    await page.fill('#in-from', value);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await fillLarge(page, '#in-from', '9'.repeat(200_000));
  await expect(result).toContainText('at most 200 characters');
});
