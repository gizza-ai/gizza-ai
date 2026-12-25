import { test, expect, fillLarge } from './fixtures';

const url = '/tools/fraction-calculator/';
const out = '#tool-output';

test('fraction-calculator: exact result text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expression', '1 1/2 + 2/3');
  await expect(page.locator(out)).toContainText('13/6', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      '1 1/2 + 2/3 = 13/6',
      '',
      'Fraction: 13/6',
      'Mixed number: 2 1/6',
      'Decimal: ≈ 2.16666666667',
      'Repeating decimal: 2.1(6)',
      '',
      'Steps',
      '  1. 1 1/2 = 3/2',
      '  2. 3/2 + 2/3 = 9/6 + 4/6 = 13/6',
    ].join('\n'),
  );
});

test('fraction-calculator: deep link with digits and without steps', async ({ page }) => {
  await page.goto(`${url}?expression=${encodeURIComponent('2/3 ÷ 5/7')}&digits=5&steps=false`);
  const result = page.locator(out);
  await expect(result).toContainText('(2/3) ÷ (5/7) = 14/15', { timeout: 15000 });
  await expect(result).toContainText('≈ 0.93333');
  await expect(result).not.toContainText('Steps');
});

// Results published on omnicalculator.com and calculatorsoup.com
test('fraction-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [chip, text] of [
    ['Add mixed numbers', '4 1/10'],
    ['Divide fractions', '1 1/2'],
    ['Simplify', '42/126 = 1/3'],
    ['Parentheses and a power', '= 119/96'],
    ['Which is bigger?', '3/4 > 5/7'],
    ['Repeating decimal to fraction', '0.1(6) = 1/6'],
  ]) {
    await page.getByRole('button', { name: chip, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('fraction-calculator: steps can be switched off', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-expression', '1/2 + 1/3');
  await expect(result).toContainText('3/6 + 2/6 = 5/6', { timeout: 15000 });
  await page.uncheck('#in-steps');
  await expect(result).not.toContainText('Steps');
  await expect(result).toContainText('5/6');
});

test('fraction-calculator: unclear or wrong input says how to fix it', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [expression, message] of [
    ['1/2 / 3/4', 'Use ÷ between fractions'],
    ['2/3^2', '(2/3)^2 or 2/(3^2)'],
    ['2(3/4)', 'Write * to multiply'],
    ['1,500', 'Write 1500 or 1.500'],
    ['1 000/3', 'Write 1000/3 without a space'],
    ['1/0', 'The denominator is 0'],
    ['1/2 + 😀', '“😀”'],
  ]) {
    await page.fill('#in-expression', expression);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await page.fill('#in-expression', '1-1/2');
  await expect(result).toContainText('write 1 1/2 with a space');
  await page.fill('#in-digits', '201');
  await expect(result).toContainText('digits must be a whole number from 1 to 200');
});

test('fraction-calculator: size limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-expression', `1${'+1'.repeat(999)}`);
  await expect(result).toContainText('= 1000', { timeout: 15000 });
  await fillLarge(page, '#in-expression', '1'.repeat(2001));
  await expect(result).toContainText('longer than 2000 characters', { timeout: 15000 });
  await fillLarge(page, '#in-expression', '9'.repeat(1001));
  await expect(result).toContainText('at most 1000 digits');
});
