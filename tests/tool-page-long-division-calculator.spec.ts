import { test, expect } from './fixtures';

const url = '/tools/long-division-calculator/';
const out = '#tool-output';
const answer = '#tool-output .ld-answer';

// By hand, and Python: divmod(1234, 5) = (246, 4).
test('long-division-calculator: stops at the remainder', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-problem', '1234 / 5');
  await page.fill('#in-work_decimals', '0');
  await expect(page.locator(answer)).toHaveText('1234 ÷ 5 = 246 remainder 4, or 246.8 as a decimal', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('All digits are used: 1234 ÷ 5 = 246 remainder 4.');
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n')).toEqual([
    '1234 ÷ 5 = 246 remainder 4, or 246.8 as a decimal',
    '',
    'Quotient   246',
    'Remainder  4',
    'Decimal    246.8',
    'Fraction   1234/5 = 246 4/5',
    'Check      5 × 246 + 4 = 1234',
    '',
    'Long division',
    '',
    '     246',
    '   _____',
    '5 ) 1234',
    '   −10',
    '    --',
    '     23',
    '    −20',
    '     --',
    '      34',
    '     −30',
    '      --',
    '       4',
    '',
    'Steps',
    '1. Use digits of 1234 from the left until 5 goes into the number: 12.',
    '2. Divide: 12 ÷ 5 gives 2. Multiply: 2 × 5 = 10. Subtract: 12 − 10 = 2. Bring down the 3: 23.',
    '3. Divide: 23 ÷ 5 gives 4. Multiply: 4 × 5 = 20. Subtract: 23 − 20 = 3. Bring down the 4: 34.',
    '4. Divide: 34 ÷ 5 gives 6. Multiply: 6 × 5 = 30. Subtract: 34 − 30 = 4.',
    '5. All digits are used: 1234 ÷ 5 = 246 remainder 4.',
  ]);
});

test('long-division-calculator: link with a repeating decimal', async ({ page }) => {
  await page.goto(`${url}?problem=7%20%C3%B7%2012`);
  await expect(page.locator(answer)).toHaveText('7 ÷ 12 = 0 remainder 7, or 0.58(3) as a decimal', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('4 is left again, as after 2 decimals.');
});

test('long-division-calculator: decimals, divisor first and a long repeating part', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-problem', '12.5 / 0.25');
  await expect(page.locator(answer)).toHaveText('12.5 ÷ 0.25 = 50', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('12.5 ÷ 0.25 becomes 1250 ÷ 25.');
  await page.fill('#in-problem', '21)945');
  await expect(page.locator(answer)).toHaveText('945 ÷ 21 = 45');
  await page.fill('#in-problem', '1/97');
  await expect(page.locator(out)).toContainText('(96 digits)');
  await expect(page.locator(out)).toContainText('set "Decimals in the written work" to 96.');
  // The wide layout scrolls by itself; the page does not.
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});

test('long-division-calculator: unclear input and errors', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-problem', '5 / 0');
  await expect(body).toContainText('The divisor is 0, and 5 ÷ 0 has no answer', { timeout: 15000 });
  await page.fill('#in-problem', '1 234 / 5');
  await expect(body).toContainText('has a space in it');
  await page.fill('#in-problem', '12:30');
  await expect(page.locator(answer)).toHaveText('12 ÷ 30 = 0 remainder 12, or 0.4 as a decimal');
  await expect(page.locator(out)).toContainText('not as a time or a ratio');
});
