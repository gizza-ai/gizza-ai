import { test, expect } from './fixtures';

const url = '/tools/triangle-solver/';
const out = '#tool-output';

// 13-14-15 is a Heronian triangle with area 84. Heights 168 ÷ 13, 12 and 11.2; inradius
// 84 ÷ 21; circumradius 65 ÷ 8; medians ½√(2b² + 2c² − a²) and so on.
test('triangle-solver: three sides', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-known', 'a=13, b=14, c=15');
  await expect(page.locator(out)).toContainText('Area = 84', { timeout: 15000 });
  const text = (await page.locator(out).textContent())!;
  expect(text.split('\n\nSteps:')[0]).toBe(
    [
      'Given: a = 13, b = 14, c = 15 (SSS, three sides)',
      '',
      'Side a = 13',
      'Side b = 14',
      'Side c = 15',
      'Angle A = 53.1301° (0.9273 rad)',
      'Angle B = 59.4898° (1.0383 rad)',
      'Angle C = 67.3801° (1.176 rad)',
      'Area = 84',
      'Perimeter = 42',
      'Heights = 12.9231 on a, 12 on b, 11.2 on c',
      'Medians = 12.9711 on a, 12.1655 on b, 11.2361 on c',
      'Inscribed circle radius = 4',
      'Circumscribed circle radius = 8.125',
      'Type = scalene, acute',
    ].join('\n'),
  );
  expect(text).toContain('√(21 × 8 × 7 × 6) = 84');
  await expect(page.locator('.tri-drawings figure')).toHaveCount(1);
  await expect(page.locator('.tri-drawings figcaption')).toHaveText('a = 13, b = 14, c = 15');
});

// The ambiguous case: both triangles, never only the acute one.
test('triangle-solver: both solutions, from a link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ known: 'A=30°, a=6, b=10', decimals: '4' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Two different triangles fit.', { timeout: 15000 });
  await expect(result).toContainText('Side c = 11.9769');
  await expect(result).toContainText('Angle B = 56.4427°');
  await expect(result).toContainText('Side c = 5.3436');
  await expect(result).toContainText('Angle B = 123.5573°');
  await expect(page.locator('.tri-drawings svg')).toHaveCount(2);
});

test('triangle-solver: one or no triangle', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-known', 'A=30, a=5, b=10');
  await expect(page.locator(out)).toContainText('Angle B = 90°', { timeout: 15000 });
  await expect(page.locator('.tri-drawings svg')).toHaveCount(1);
  for (const [known, message] of [
    ['A=30, a=4, b=10', 'a = 4 is too short. With A = 30° and b = 10 it must be at least b × sin A = 5.'],
    ['a=1, b=2, c=5', 'a + b = 1 + 2 = 3 is not more than c = 5'],
    ['A=100, B=80, c=5', 'A + B = 100° + 80° = 180° leaves nothing for C'],
    ['A=60, B=70, C=50', 'Three angles do not fix the size'],
    ['5, 7, 60°', 'does not say which one'],
  ]) {
    await page.fill('#in-known', known);
    await expect(page.locator(out)).toContainText(message, { timeout: 15000 });
    await expect(page.locator('.tri-drawings')).toBeHidden();
  }
});

test('triangle-solver: right triangle, units and numbers without names', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-known', 'a=3 m, c=5 m');
  await page.check('#in-right_triangle');
  await expect(page.locator(out)).toContainText('Side b = 4 m', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Area = 6 m²');
  await page.uncheck('#in-right_triangle');
  await page.fill('#in-known', '3 4 5');
  await expect(page.locator(out)).toContainText('were read as the three sides: a = 3, b = 4, c = 5', { timeout: 15000 });
});

// c = √39 = 6.2449979984
test('triangle-solver: radians and decimals', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-known', 'a=5, b=7, C=pi/3');
  await page.fill('#in-decimals', '10');
  await page.selectOption('#in-angle_unit', 'radians');
  await expect(page.locator(out)).toContainText('Side c = 6.2449979984', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Angle C = 1.0471975512 rad (60°)');
  await page.fill('#in-decimals', '');
  await expect(page.locator(out)).toContainText('Side c = 6.245\n', { timeout: 15000 });
  await page.fill('#in-known', 'a=5, b=7, C=60');
  await expect(page.locator(out)).toContainText('If you mean degrees, write C = 60°', { timeout: 15000 });
});

test('triangle-solver: examples replace each other', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Right triangle from two parts' }).click();
  await expect(page.locator(out)).toContainText('Side b = 4 m', { timeout: 15000 });
  await page.getByRole('button', { name: 'Three sides: 13, 14, 15' }).click();
  await expect(page.locator(out)).toContainText('Area = 84', { timeout: 15000 });
  await expect(page.locator('#in-right_triangle')).not.toBeChecked();
});

// The link that the page itself prints has the checkbox on.
test('triangle-solver: printed link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('code', { hasText: '?known=' }).first().textContent())!.trim();
  await page.goto(url + link.slice(link.indexOf('?')));
  await expect(page.locator(out)).toContainText('Side c = 5\n', { timeout: 15000 });
  await expect(page.locator('#in-right_triangle')).toBeChecked();
});
