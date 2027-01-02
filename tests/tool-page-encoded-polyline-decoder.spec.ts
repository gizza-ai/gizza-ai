import { test, expect, fillLarge } from './fixtures';

const url = '/tools/encoded-polyline-decoder/';
const out = '#tool-output';
const box = '#tool-output .poly-output';
const google = '_p~iF~ps|U_ulLnnqC_mqNvxq`@';

// Google, Encoded Polyline Algorithm Format: the worked example, both ways.
// Length: Python haversine 2.9.0.
test('encoded-polyline-decoder: Google example, both ways', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-input', google);
  await expect(page.locator(box)).toBeVisible({ timeout: 15000 });
  expect(await page.locator(box).textContent()).toBe('38.5, -120.2\n40.7, -120.95\n43.252, -126.453');
  await expect(page.locator(out)).toContainText('Decoded 3 points with precision 5, from 38.5, -120.2 to 43.252, -126.453, 788.907 km long');
  await expect(page.locator(out)).toContainText('Bounding box: south 38.5, west -126.453, north 43.252, east -120.2');
  await expect(page.locator('.poly-notes')).toHaveCount(0);
  await page.fill('#in-input', '(38.5, -120.2), (40.7, -120.95), (43.252, -126.453)');
  await expect(page.locator(box)).toHaveText(google);
});

// Python polyline 2.0.5: encode(points, 6).
test('encoded-polyline-decoder: deep link with every parameter', async ({ page }) => {
  const q = new URLSearchParams({ input: '_izlhA~rlgdF_{geC~ywl@_kwzCn`{nI', precision: '6', format: 'geojson', order: 'lat_lon', escaped: 'no' });
  await page.goto(`${url}?${q}`);
  await expect(page.locator(box)).toHaveText('{"type":"LineString","coordinates":[[-120.2,38.5],[-120.95,40.7],[-126.453,43.252]]}', { timeout: 15000 });
  await expect(page.locator('#in-precision')).toHaveValue('6');
  await expect(page.locator('#in-format')).toHaveValue('geojson');
  await expect(page.locator('#in-escaped')).toHaveValue('no');
});

test('encoded-polyline-decoder: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(box)).toBeVisible({ timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('encoded-polyline-decoder: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ["Decode Google's example", '43.252, -126.453'],
    ['polyline6 to GeoJSON', '[-126.453,43.252]'],
    ['Encode coordinates', google],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(box)).toContainText(text, { timeout: 15000 });
    await expect(page.locator('.poly-notes')).toHaveCount(0);
  }
});

test('encoded-polyline-decoder: download has only the file', async ({ page }) => {
  await page.goto(url);
  await page.selectOption('#in-format', 'gpx');
  await page.fill('#in-input', google);
  const link = page.getByRole('link', { name: 'Download route.gpx' });
  await expect(link).toBeVisible({ timeout: 15000 });
  const text = await page.evaluate(async (u) => (await fetch(u!)).text(), await link.getAttribute('href'));
  expect(text.startsWith('<?xml version="1.0"')).toBe(true);
  expect(text.match(/<trkpt /g)).toHaveLength(3);
  expect(text.trim().endsWith('</gpx>')).toBe(true);
});

// Encoded with Python polyline 2.0.5 from 52.5, 13.4; 52.49985, 13.4; 52.49985, 13.4002.
test('encoded-polyline-decoder: doubled backslashes', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-input', String.raw`"_|l_I_expA\\??g@"`);
  await expect(page.locator(box)).toBeVisible({ timeout: 15000 });
  expect(await page.locator(box).textContent()).toBe('52.5, 13.4\n52.49985, 13.4\n52.49985, 13.4002');
  await expect(page.locator('.poly-notes')).toContainText('was read as one');
  await page.fill('#in-input', '52.5, 13.4\n52.49985, 13.4\n52.49985, 13.4002');
  await expect(page.locator(box)).toHaveText(String.raw`_|l_I_expA\??g@`);
  await expect(page.getByRole('button', { name: 'Copy for source code' })).toBeVisible();
});

test('encoded-polyline-decoder: unclear input and mistakes', async ({ page }) => {
  await page.goto(url);
  for (const [input, text] of [
    ['_izlhA~rlgdF_{geC~ywl@_kwzCn`{nI', 'Set precision to 6: the first point is then 38.5, -120.2.'],
    ['-120.2, 38.5', 'If the longitude comes first, set order to lon_lat.'],
    ['51,5', 'latitude 51, longitude 5'],
    ['38,5;-120,2', 'read as decimal commas'],
    ['[[38.5,-20.2],[40.7,-20.95]]', 'set order to lon_lat'],
    ['_p~iF~ps|U_ulLnnq', 'ends in the middle of a value'],
    ['_p~iF~ps|U\n_ulLnnqC', 'separate polyline'],
    ['BFoz5xJ67i1B1B7PzIhaxL7Y', 'HERE flexible polylines'],
    ['{"points": "_p~iF~ps|U"}', 'the text between its quotes'],
    ['Zoë 😀', "character 3 is 'ë'"],
  ]) {
    await page.fill('#in-input', input);
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-input', '');
  await expect(page.locator(out)).toHaveText('');
});

test('encoded-polyline-decoder: limits', async ({ page }) => {
  await page.goto(url);
  // With | between the points: browsers need over 30 s to lay out a text field of 100,000 lines.
  await fillLarge(page, '#in-input', '1.5,2|'.repeat(100000));
  await expect(page.locator(out)).toContainText('Encoded 100,000 points', { timeout: 30000 });
  await fillLarge(page, '#in-input', '1.5,2|'.repeat(100001));
  await expect(page.locator(out)).toContainText('more than 100000 points', { timeout: 30000 });
  // "?" is the value 0: 100,000 times the point 0, 0.
  await fillLarge(page, '#in-input', '?'.repeat(200000));
  await expect(page.locator(out)).toContainText('Decoded 100,000 points', { timeout: 30000 });
  await expect(page.locator('.poly-notes')).toContainText('Only the first 100,000 characters are shown');
});
