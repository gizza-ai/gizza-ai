import { test, expect } from './fixtures';

const url = '/tools/fuel-mix-calculator/';
const out = '#tool-output';
const answer = '#tool-output .mix-answer';

// By hand: 128 ÷ 50 = 2.56 US fl oz; 3785.411784 ÷ 50 = 75.708 mL. Oil bottles: 2.6 fl oz per gallon.
test('fuel-mix-calculator: oil for a US gallon', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-ratio', '50:1');
  await expect(page.locator(out)).toHaveText('Now enter an amount, such as 5 L or 1 US gal.', { timeout: 15000 });
  await page.fill('#in-amount', '1 US gal');
  await expect(page.locator(answer)).toHaveText('Add 2.56 US fl oz (75.71 mL) of oil to 1 US gal of fuel (50:1)');
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n')).toEqual([
    'Add 2.56 US fl oz (75.71 mL) of oil to 1 US gal of fuel (50:1)',
    '',
    '               Oil    Fuel     Mix',
    'L          0.07571   3.785   3.861',
    'mL           75.71   3,785   3,861',
    'US gal        0.02       1    1.02',
    'US fl oz      2.56     128   130.6',
    'imp gal    0.01665  0.8327  0.8493',
    'imp fl oz    2.665   133.2   135.9',
    '',
    'Oil is 2% of the fuel and 1.961% of the mix',
    '',
    'Steps',
    '- 1 US gal = 128 US fl oz',
    '- oil = fuel ÷ 50 = 128 US fl oz ÷ 50 = 2.56 US fl oz',
  ]);
});

// By hand: 5000 ÷ 51 = 98.039 mL and 5000 × 50 ÷ 51 = 4901.96 mL.
test('fuel-mix-calculator: link with the finished mix', async ({ page }) => {
  await page.goto(`${url}?ratio=50%3A1&amount=5%20L&amount_is=mix`);
  await expect(page.locator(answer)).toHaveText('For 5 L of finished mix, use 98.04 mL of oil and 4.902 L of fuel (50:1)', { timeout: 15000 });
});

test('fuel-mix-calculator: from the oil, a percentage and a gallon without a country', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-ratio', '2%');
  await page.fill('#in-amount', '100 mL');
  await page.selectOption('#in-amount_is', 'oil');
  await expect(page.locator(answer)).toHaveText('100 mL of oil is enough for 5 L of fuel (50:1)', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('2% was read as oil as a share of the fuel');
  await page.selectOption('#in-amount_is', 'fuel');
  await page.fill('#in-ratio', '40:1');
  await page.fill('#in-amount', '1 gal');
  await expect(page.locator(answer)).toHaveText('Add 3.2 US fl oz (94.64 mL) of oil to 1 US gal of fuel (40:1)');
  await expect(page.locator(out)).toContainText('For imperial gallons (4.546 L each): Add 4 imp fl oz (113.7 mL) of oil to 1 imp gal of fuel (40:1).');
});

test('fuel-mix-calculator: unclear input', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-ratio', '50:1');
  await page.fill('#in-amount', '5');
  await expect(body).toContainText('Write 5 L, 5 mL, 5 US gal or 5 imp gal', { timeout: 15000 });
  await page.fill('#in-amount', '1 gal 16 oz');
  await expect(body).toContainText('could not be read as one volume');
  await page.fill('#in-amount', '5 L');
  await page.fill('#in-ratio', '5:1');
  await expect(body).toContainText('outside the limits, 8:1 to 200:1');
});
