import { test, expect, fillLarge } from './fixtures';

const url = '/tools/polynomial-roots/';
const out = '#tool-output';

test('polynomial-roots: exact result text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-polynomial', '1, 0, 0, -1');
  await expect(page.locator(out)).toContainText('x^3 - 1 = 0', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'x^3 - 1 = 0',
      'Degree 3: 1 real root and 2 complex roots',
      '',
      'Real roots',
      '  x = 1',
      '',
      'Complex roots',
      '  x = (-1 + i√3)/2 ≈ -0.5 + 0.8660254038i',
      '  x = (-1 - i√3)/2 ≈ -0.5 - 0.8660254038i',
      '',
      'Factored',
      '  (x - 1)(x^2 + x + 1)',
    ].join('\n'),
  );
});

// NumPy manual, numpy.roots: [3.2, 2, 1] gives -0.3125 +- 0.46351241j
test('polynomial-roots: deep link, digits', async ({ page }) => {
  await page.goto(`${url}?polynomial=${encodeURIComponent('3.2, 2, 1')}&digits=8`);
  await expect(page.locator(out)).toContainText('≈ -0.3125 + 0.46351241i', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('≈ -0.3125 - 0.46351241i');
});

test('polynomial-roots: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: 'Cubic with whole roots' }).click();
  await expect(result).toContainText('(x - 1)(x - 2)(x - 3)', { timeout: 15000 });
  await page.getByRole('button', { name: 'Repeated roots' }).click();
  await expect(result).toContainText('x = 1  (multiplicity 3)');
  await expect(result).toContainText('x = -1  (multiplicity 2)');
  // OEIS A160155: 1.16730397826141868425604589985484218072...
  await page.getByRole('button', { name: 'Quintic, 30 digits' }).click();
  await expect(result).toContainText('x ≈ 1.16730397826141868425604589985');
  await page.getByRole('button', { name: 'Equation' }).click();
  await expect(result).toContainText('x^4 - 5x^2 + 6 = 0');
  await expect(result).toContainText('x = √2 ≈ 1.414213562');
  await page.getByRole('button', { name: 'Complex roots' }).click();
  await expect(result).toContainText('-0.5 + 0.8660254038i');
  await expect(result).not.toContainText('√2');
});

test('polynomial-roots: order of the coefficients', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-polynomial', '-6 1 1');
  await expect(result).toContainText('-6x^2 + x + 1 = 0', { timeout: 15000 });
  await page.selectOption('#in-order', 'lowest-first');
  await expect(result).toContainText('x^2 + x - 6 = 0');
  await expect(result).toContainText('x = -3');
});

test('polynomial-roots: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [polynomial, message] of [
    ['5', 'One number is not enough'],
    ['0, 7', 'so it has no roots'],
    ['1,500, 3, 2', 'could separate two coefficients or be part of one number'],
    ['x^2 + y', 'two variables, x and y'],
    ['x2 + 1', 'Write x^2 for a power'],
    ['x^2 + 2i', 'Complex coefficients are not supported'],
    ['x + 😀', '"😀" is not expected'],
  ]) {
    await page.fill('#in-polynomial', polynomial);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await page.fill('#in-polynomial', '1, 0, -2');
  await page.fill('#in-digits', '51');
  await expect(result).toContainText('digits must be a whole number from 3 to 50');
});

test('polynomial-roots: size limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-polynomial', Array(101).fill('1').join('\n'));
  await expect(result).toContainText('Degree 100: no real roots and 100 complex roots', { timeout: 30000 });
  await fillLarge(page, '#in-polynomial', Array(102).fill('1').join('\n'));
  await expect(result).toContainText('There are 102 coefficients. The highest supported degree is 100', { timeout: 15000 });
  await fillLarge(page, '#in-polynomial', `x + 1${' '.repeat(4996)}`);
  await expect(result).toContainText('longer than 5000 characters');
});
