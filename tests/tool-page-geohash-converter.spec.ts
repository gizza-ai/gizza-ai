import { test, expect, fillLarge } from './fixtures';

const url = '/tools/geohash-converter/';
const out = '#tool-output';

// Wikipedia, "Geohash": 57.64911, 10.40744 is u4pruydqqvj. Corners and neighbors: python-geohash 0.9.2.
test('geohash-converter: exact text for one point', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.selectOption('#in-precision', '11');
  await page.fill('#in-locations', '57.64911, 10.40744');
  await expect(result).toContainText('Geohash: u4pruydqqvj', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Geohash: u4pruydqqvj',
      'Coordinates read as: 57.64911° N, 10.40744° E',
      '',
      'Cell (latitude, longitude)',
      'Center: 57.6491106, 10.4074397',
      'South-west corner: 57.6491099597, 10.4074390233',
      'North-east corner: 57.6491113008, 10.4074403644',
      'Error of the center: ±0.000000671° latitude, ±0.000000671° longitude',
      'Height: 0.0000013411° (about 14.9 cm)',
      'Width: 0.0000013411° (about 8.01 cm at the center)',
      '',
      'Parent: u4pruydqqv',
      '',
      'Neighbors',
      'N: u4pruydqqvm',
      'NE: u4pruydqqvq',
      'E: u4pruydqqvn',
      'SE: u4pruydqquy',
      'S: u4pruydqquv',
      'SW: u4pruydqquu',
      'W: u4pruydqqvh',
      'NW: u4pruydqqvk',
      '',
      'Children',
      'u4pruydqqvj0 u4pruydqqvj1 u4pruydqqvj2 u4pruydqqvj3 u4pruydqqvj4 u4pruydqqvj5 u4pruydqqvj6 u4pruydqqvj7',
      'u4pruydqqvj8 u4pruydqqvj9 u4pruydqqvjb u4pruydqqvjc u4pruydqqvjd u4pruydqqvje u4pruydqqvjf u4pruydqqvjg',
      'u4pruydqqvjh u4pruydqqvjj u4pruydqqvjk u4pruydqqvjm u4pruydqqvjn u4pruydqqvjp u4pruydqqvjq u4pruydqqvjr',
      'u4pruydqqvjs u4pruydqqvjt u4pruydqqvju u4pruydqqvjv u4pruydqqvjw u4pruydqqvjx u4pruydqqvjy u4pruydqqvjz',
    ].join('\n'),
  );
});

test('geohash-converter: deep link decodes', async ({ page }) => {
  await page.goto(`${url}?locations=EZS42`);
  const result = page.locator(out);
  await expect(result).toContainText('Center: 42.605, -5.603', { timeout: 15000 });
  await expect(result).toContainText('South-west corner: 42.5830078125, -5.625');
  await expect(result).toContainText('North-east corner: 42.626953125, -5.5810546875');
});

test('geohash-converter: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [name, text] of [
    ['Coordinates to geohash', 'Geohash: u4pruydqqvj'],
    ['Geohash to coordinates', 'Geohash: ezs42'],
    ['Mixed list', 'Converted 4 of 4 places.'],
    ['GeoJSON order', 'were read as longitude, latitude'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await expect(result).toContainText('"[2.29448, 48.85837]",u09tunqu,');
});

test('geohash-converter: mistakes and unclear input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [text, answer] of [
    ['dr5l', "'l' is not in the geohash alphabet"],
    ['-122.42, 37.77', 'set order to lon_lat'],
    ['u4pruydqqvj8x', 'at most 12 characters here, and this has 13'],
    ['37.77-122.42', 'Put a comma between latitude and longitude'],
    ['52 13', 'Read as latitude 52 and longitude 13'],
    ['57.6, 10.4\nLondon', 'Line 2, "London": \'L\' is not in the geohash alphabet'],
  ]) {
    await page.fill('#in-locations', text);
    await expect(result).toContainText(answer, { timeout: 15000 });
  }
});

test('geohash-converter: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const list = (n: number) => Array.from({ length: n }, (_, i) => `${(i % 170) - 85}.5, ${(i % 350) - 175}.25`).join('\n');
  await fillLarge(page, '#in-locations', list(5000));
  await expect(result).toContainText('Converted 5000 of 5000 places.', { timeout: 30000 });
  await fillLarge(page, '#in-locations', list(5001));
  await expect(result).toContainText('locations has more than 5000 places.', { timeout: 30000 });
});
