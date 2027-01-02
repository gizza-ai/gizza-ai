import { test, expect } from './fixtures';

const url = '/tools/vector-calc/';
const out = '#tool-output';

// Expected values: a × b as in the numpy.cross manual; √54 = 3√6
test('vector-calc: cross product with steps', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-a', '(1, 2, 3)');
  await page.fill('#in-b', '4i + 5j + 6k');
  await expect(page.locator(out)).toContainText('a · b = 32', { timeout: 15000 });
  await page.selectOption('#in-operation', 'cross');
  await expect(page.locator(out)).toContainText('The order matters', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n')).toEqual([
    'a = (1, 2, 3)',
    'b = (4, 5, 6)',
    '',
    'a × b = (-3, 6, -3)',
    '|a × b|, the area of the parallelogram = √54 = 3√6 ≈ 7.348469228',
    'Area of the triangle, half of that = 3√6/2 ≈ 3.674234614',
    '',
    'Steps',
    'x: 2×6 - 3×5 = 12 - 15 = -3',
    'y: 3×4 - 1×6 = 12 - 6 = 6',
    'z: 1×5 - 2×4 = 5 - 8 = -3',
    'The order matters: b × a = (3, -6, 3)',
    '|a × b| = √((-3)² + 6² + (-3)²) = √(9 + 36 + 9) = √54',
  ]);
});

test('vector-calc: links', async ({ page }) => {
  await page.goto(`${url}?a=1,2,3&b=4,5,6&operation=angle`);
  await expect(page.locator(out)).toContainText('Angle between a and b ≈ 12.93315449°', { timeout: 15000 });
  await page.goto(`${url}?a=1,0,0&b=0,1,0&c=1,1,5&operation=triple`);
  await expect(page.locator(out)).toContainText('a · (b × c) = (a × b) · c = 5', { timeout: 15000 });
});

test('vector-calc: errors say what to change', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-a', '1,5, 2,5');
  await expect(body).toContainText('Vector a: Some commas have a space and some do not', { timeout: 15000 });
  await page.fill('#in-a', '1,5; 2,5');
  await expect(page.locator(out)).toContainText('a = (1.5, 2.5)', { timeout: 15000 });
  await page.fill('#in-b', '1 2 3');
  await expect(body).toContainText('If a lies in the xy-plane, write (1.5, 2.5, 0).', { timeout: 15000 });
  await page.fill('#in-b', '0 0');
  await page.selectOption('#in-operation', 'angle');
  await expect(body).toContainText('b is the zero vector, which has no direction', { timeout: 15000 });
});
