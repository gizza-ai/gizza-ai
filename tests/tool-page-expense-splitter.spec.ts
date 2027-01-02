import { test, expect } from './fixtures';

const url = '/tools/expense-splitter/';
const out = '#tool-output';
const answer = '#tool-output .es-answer';

// 120 / 3 = 40 each, by hand.
test('expense-splitter: shared by everyone', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expenses', 'Ann paid 90\nBob paid 30\nCy paid 0');
  await expect(page.locator(answer)).toHaveText('Cy pays Ann 40.00 Bob pays Ann 10.00', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(0, 14)).toEqual([
    'Cy pays Ann 40.00',
    'Bob pays Ann 10.00',
    '',
    'Person  Balance    Paid   Share',
    'Ann      +50.00   90.00   40.00',
    'Bob      -10.00   30.00   40.00',
    'Cy       -40.00    0.00   40.00',
    'Total      0.00  120.00  120.00',
    'Balance: + gets money back, - owes',
    '',
    'Total spent: 120.00',
    '',
    'How each line was read',
    'Line 1: Ann paid 90.00, shared by everyone (3 people): 30.00 each',
  ]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});

test('expense-splitter: link with named people and a repayment', async ({ page }) => {
  const text = 'Ann paid $60 for Bob and Cy\nBob gave Ann $20';
  await page.goto(`${url}?expenses=${encodeURIComponent(text)}`);
  await expect(page.locator(answer)).toHaveText('Cy pays Ann $30.00 Bob pays Ann $10.00', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Line 1: Ann paid $60.00, shared by Bob, Cy: $30.00 each');
  await expect(page.locator(out)).toContainText('Ann paid but has no share');
  await expect(page.locator(out)).toContainText('Total spent: $60.00');
});

test('expense-splitter: CSV with an extra cent', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expenses', 'payer,amount,for\nAnn,100,"Ann, Bob, Cy"');
  await expect(page.locator(answer)).toHaveText('Bob pays Ann 33.33 Cy pays Ann 33.33', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('33.34 for Ann, 33.33 for each other person');
});

test('expense-splitter: errors name the line', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-expenses', 'Ann paid 90\nBob owes Ann 20');
  await expect(body).toContainText('Line 2: "Bob owes Ann 20" is not one of the accepted lines.', { timeout: 15000 });
  await page.fill('#in-expenses', 'Ann paid $90\nBob paid €30');
  await expect(body).toContainText('two different currency signs: $ in line 1 and € in line 2');
  await page.fill('#in-expenses', 'Ann paid 90 for dinner');
  await expect(body).toContainText('"dinner" is not known as a person.');
});

// Two groups that each add up to zero: 60 = 30 + 30 and 40 = 40, so 3 payments and not 4.
test('expense-splitter: the fewest payments, with what was bought', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expenses', '- Ann paid 60 for Cy, Dee (dinner)\n- Bob paid 40 for Eve\n- Eve paid 0\n- Cy paid 0\n- Dee paid 0');
  await expect(page.locator(answer)).toHaveText('Eve pays Bob 40.00 Cy pays Ann 30.00 Dee pays Ann 30.00', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Line 1 (dinner): Ann paid 60.00, shared by Cy, Dee: 30.00 each');
});
