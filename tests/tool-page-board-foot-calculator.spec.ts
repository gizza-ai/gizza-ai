import { test, expect } from './fixtures';

const url = '/tools/board-foot-calculator/';
const out = '#tool-output';
const total = '#tool-output .board-total';

// By hand: 2 × 4 × 8 ÷ 12 = 5.333, × 10 = 53.33, × $4.50 = $240; 53.333 × 0.002359737 = 0.1259 m³.
test('board-foot-calculator: ten 2x4x8 with a price', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-boards', '10 pcs 2x4x8');
  await page.fill('#in-price', '$4.50');
  await expect(page.locator(total)).toHaveText('Total: 53.33 board feet (0.1259 m³), $240.00 at $4.50 per board foot', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.split('\n').slice(1, 10)).toEqual([
    '10 boards, 80 linear ft in total',
    '',
    'Size             Qty  bf each     bf     Cost',
    '2 × 4 in × 8 ft   10    5.333  53.33  $240.00',
    '',
    'Steps',
    '- 2 in × 4 in × 8 ft ÷ 12 ≈ 5.333 board feet',
    '- 5.333 × 10 ≈ 53.33 board feet',
    '- 53.33 × $4.50 ≈ $240.00',
  ]);
  // 1.5 × 3.5 × 8 ÷ 12 × 10 = 35
  expect(text).toContain('With the planed sizes the total is 35 board feet');
});

// 4 + 25 + 9.333 = 38.33; × 1.1 = 42.17; × $9 = $379.50
test('board-foot-calculator: a list with waste', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-boards', '4/4 x 6 in x 8 ft\n3 pcs 5/4 x 8 in x 10 ft\n8/4 x 7 in x 96 in');
  await page.fill('#in-price', '9');
  await page.fill('#in-waste_percent', '10');
  await expect(page.locator(total)).toHaveText('Total with 10% waste: 42.17 board feet (0.0995 m³), 379.50 at 9.00 per board foot', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Without waste: 38.33 board feet (0.09046 m³), 345.00 at 9.00 per board foot');
});

test('board-foot-calculator: link with linear feet', async ({ page }) => {
  await page.goto(`${url}?boards=100%20lf%20of%201x6`);
  await expect(page.locator(total)).toHaveText('Total: 50 board feet (0.118 m³)', { timeout: 15000 });
});

test('board-foot-calculator: unclear input', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-boards', '2x4x96');
  await expect(body).toContainText('Write 96 in for inches (that is 8 ft), or 96 ft for feet', { timeout: 15000 });
  await page.fill('#in-boards', '2x4x8\n1x6x8x10');
  await expect(body).toContainText('Board 2 of 2, "1x6x8x10": there are four values, and it is not clear which one is the quantity');
  await page.fill('#in-boards', '2x4x8\n1x6x8 x10');
  // 5.333 + 40
  await expect(page.locator(total)).toHaveText('Total: 45.33 board feet (0.107 m³)');
});
