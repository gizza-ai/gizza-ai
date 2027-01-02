import { test, expect } from './fixtures';

const url = '/tools/feet-inches-calculator/';
const out = '#tool-output';

// 63 1/2 + 33 3/4 = 97 1/4 in, × 25.4 = 2470.15 mm
test('feet-inches-calculator: adds two lengths', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-a', `5'3-1/2"`);
  await page.fill('#in-b', `2’ 9¾”`);
  await expect(page.locator(out)).toContainText('97 1/4"', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      `5' 3 1/2" + 2' 9 3/4" = 8' 1 1/4"`,
      '',
      `Feet and inches = 8' 1 1/4"`,
      'Inches only = 97 1/4"',
      'Decimal inches = 97.25 in',
      'Decimal feet ≈ 8.104167 ft',
      'Metric = 2470.15 mm, 247.015 cm, 2.47015 m',
      'Rounding: none, the length is exact in steps of 1/16 in',
      '',
      'How the input was read:',
      `a: 5'3-1/2"  →  5 ft 3 1/2 in`,
      'b: 2’ 9¾”  →  2 ft 9 3/4 in',
    ].join('\n'),
  );
});

// 1000 ÷ 25.4 = 39.37007874 in; the nearest 1/64 is 39 24/64 and the nearest 1/2 is 39 1/2.
test('feet-inches-calculator: metric from a link, and rounding', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ a: '1000 mm', operation: 'convert', round_to: '1/16' })}`);
  const result = page.locator(out);
  await expect(result).toContainText(`1000 mm ≈ 3' 3 3/8"`, { timeout: 15000 });
  await expect(result).toContainText('Decimal inches ≈ 39.3701 in');
  await expect(result).toContainText('about 0.00492126 in (0.125 mm) longer than the exact length');
  await page.selectOption('#in-round_to', '1/2');
  await expect(result).toContainText(`1000 mm ≈ 3' 3 1/2"`, { timeout: 15000 });
});

// 12.5 × 10.25 = 128.125; 150 ÷ 5 = 30 in; 150 ÷ 16 = 9.375
test('feet-inches-calculator: area, volume and division', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-a', `12' 6"`);
  await page.fill('#in-b', `10' 3"`);
  await page.selectOption('#in-operation', 'multiply');
  await expect(result).toContainText(`12' 6" × 10' 3" = 128.125 sq ft`, { timeout: 15000 });
  await page.selectOption('#in-operation', 'divide');
  await page.fill('#in-b', '5');
  await expect(result).toContainText(`12' 6" ÷ 5 = 2' 6"`, { timeout: 15000 });
  await page.fill('#in-b', '16"');
  await expect(result).toContainText('Whole pieces = 9', { timeout: 15000 });
  await page.getByRole('button', { name: 'Concrete slab in cubic yards' }).click();
  await expect(result).toContainText('Cubic yards ≈ 1.48148 cu yd', { timeout: 15000 });
});

test('feet-inches-calculator: unclear input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-a', '5 3 1/2');
  await expect(result).toContainText('5 has no mark and was read as feet: 5 ft 3 1/2 in', { timeout: 15000 });
  await page.fill('#in-a', "5.5'");
  await expect(result).toContainText(`5.5 ft = 5' 6"`, { timeout: 15000 });
  await page.fill('#in-a', '63 1/2');
  await expect(result).toContainText('Field a is 63 1/2, without a unit. Write 63 1/2" for inches', { timeout: 15000 });
  await page.fill('#in-a', `5' + 3"`);
  await expect(result).toContainText('Put the lengths in a, b and c, and choose the operation', { timeout: 15000 });
});
