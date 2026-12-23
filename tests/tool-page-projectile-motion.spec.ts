import { test, expect, fillLarge } from './fixtures';
import { readFile } from 'node:fs/promises';

const url = '/tools/projectile-motion/';
const out = '#tool-output';
const picture = '.pm-picture img';

// albert.io (2026-12-24): 20 m/s at 45° with g = 9.8 gives 2.886 s, 40.82 m and 10.20 m.
test('projectile-motion: exact result and picture', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator(picture)).toBeHidden();
  await page.fill('#in-speed', '20');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-angle', '45');
  await page.fill('#in-gravity', '9.8');
  await expect(page.locator(out)).toContainText('Range: 40.8163 m', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Range: 40.8163 m',
      'Maximum height: 10.2041 m, after 1.44308 s at a distance of 20.4082 m',
      'Flight time: 2.88615 s',
      'Impact: 20 m/s at 45° below the horizontal',
      'Velocity at launch: horizontal 14.1421 m/s, vertical 14.1421 m/s',
      'Velocity at impact: horizontal 14.1421 m/s, vertical -14.1421 m/s',
      'Path: y = x - 0.0245x² (x and y in m)',
      '',
      'Used for this result',
      'Launch speed: 20 m/s',
      'Launch angle: 45°',
      'Launch height: 0 m',
      'Landing height: 0 m',
      'Gravity: 9.8 m/s²',
      'Air resistance, wind and spin are ignored.',
      '',
      'Farthest possible at this speed: 40.8163 m, at 45°',
    ].join('\n'),
  );
  await expect(page.locator(picture)).toBeVisible();
  await expect.poll(() => page.locator(picture).evaluate((el: HTMLImageElement) => el.naturalWidth)).toBe(720);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByText('Download picture (SVG)').click()]);
  expect(download.suggestedFilename()).toBe('projectile-motion.svg');
  const svg = await readFile(await download.path(), 'utf8');
  expect(svg).toContain('Range 40.8163 m, maximum height 10.2041 m, flight time 2.88615 s');
  expect(svg.match(/stroke-linecap="round"/g)).toHaveLength(1);
});

// OpenStax University Physics Vol. 1, Example 4.8: 3.79 s, 26.5 m/s, 36.9° below the horizontal.
test('projectile-motion: deep link with every field', async ({ page }) => {
  const query = new URLSearchParams({
    speed: '108 km/h', angle: '45', height: '-10', landing_height: '0', distance: '40', gravity: '9.8 m/s2', units: 'metric', table_points: '3',
  });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('Flight time: 3.79', { timeout: 15000 });
  await expect(result).toContainText(/Impact: 26\.5\d* m\/s at 36\.9\d*° below/);
  await expect(result).toContainText('Launch speed: 30 m/s (108 km/h)');
  await expect(result).toContainText('At a distance of 40 m: height');
  const lines = ((await result.textContent()) ?? '').split('\n');
  expect(lines.filter((l) => l.split(',').length === 6)).toHaveLength(4);
});

test('projectile-motion: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText(`gizza tool projectile-motion "20 m/s" 'angle=45'`);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Range: 42.2372 m', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('At a distance of 30 m: height 9.43504 m');
});

test('projectile-motion: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['20 m/s at 45°', 'Range: 40.7886 m'],
    ['Thrown from a 100 m cliff', 'Flight time: 4.51601 s'],
    ['On the moon', 'Gravity: 1.62 m/s² (Moon)'],
    ['Free throw: which angle?', 'Launch angle needed: 30.0286° (low path) or 71.6401° (high path)'],
    // OpenStax University Physics Vol. 1, Example 4.9: 31.9 m/s.
    ['Golf: speed for 90 m', 'Launch speed needed: 31.9131 m/s'],
    ['Height at a wall', 'At a distance of 50 m: height 10.0322 m'],
    ['60 mph in feet', 'Launch speed: 88 ft/s (60 mph)'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(picture)).toBeVisible();
  }
});

test('projectile-motion: solving with an empty field, and imperial units', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-angle', '70');
  await page.fill('#in-distance', '90');
  await page.fill('#in-gravity', '9.8');
  await expect(result).toContainText('Launch speed needed: 37.04', { timeout: 15000 });
  await page.fill('#in-angle', '');
  await page.fill('#in-speed', '40');
  await expect(result).toContainText('Low path');
  await expect(page.locator(picture)).toHaveAttribute('alt', /^Projectile paths: 40 m\/s at /);
  await page.fill('#in-gravity', '');
  await page.selectOption('#in-units', 'imperial');
  await expect(result).toContainText('too slow');
  await expect(result).toContainText('Note: speed: 40 was read as feet per second');
  await expect(page.locator(picture)).toBeHidden();
  await page.fill('#in-speed', '40 mph');
  // v² = 40 mph and sin(2a) = g d / v² = 32.174 · 90 / 58.6667² give 28.6 and 61.4 degrees.
  await expect(result).toContainText(/Launch angle needed: 28\.6\d*° \(low path\) or 61\.3\d*° \(high path\)/);
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
  await expect(page.locator(picture)).toBeHidden();
});

test('projectile-motion: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-angle', '45');
  for (const [field, input, text, shown] of [
    ['speed', '1,500', 'it could be 1500 or 1.500', false],
    ['speed', '20 m/h', '20 mph or 20 km/h', false],
    ['speed', '20 é😀', 'not a known unit', false],
    ['speed', '12,5', 'was read as 12.5', true],
    ['height', '-20', 'landing_height 20 m', false],
    ['height', '10M', '10 m or 10 mi', false],
    ['height', '5.11 ft', 'not as 5 ft 11 in', true],
    ['gravity', '32.2', '32.2 ft/s2 or 32.2 m/s2', false],
    ['gravity', '-9.8', 'minus sign was dropped', true],
    ['angle', '135', 'use 45', false],
    ['angle', '0.785', 'For radians, write 0.785 rad', true],
  ] as const) {
    await page.fill(`#in-${field}`, input);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(page.locator(picture)).toBeVisible({ visible: shown });
  }
});

test('projectile-motion: limits', async ({ page }) => {
  await page.goto(`${url}?speed=20&angle=45`);
  const result = page.locator(out);
  await expect(result).toContainText('Range: 40.7886 m', { timeout: 15000 });
  await page.fill('#in-table_points', '500');
  await expect(result).toContainText('time_s,x_m,y_m');
  expect(((await result.textContent()) ?? '').split('\n').filter((l) => l.split(',').length === 6)).toHaveLength(501);
  await page.fill('#in-table_points', '501');
  await expect(result).toContainText('from 2 to 500');
  await page.fill('#in-table_points', '0');
  await fillLarge(page, '#in-speed', '20'.padEnd(200_000, '0'));
  await expect(result).toContainText('longer than 60 characters');
  await page.fill('#in-speed', '100001');
  await expect(result).toContainText('between 0.001 and 100000 m/s');
  await page.fill('#in-speed', '100000');
  await expect(result).toContainText('curve of the planet');
});
