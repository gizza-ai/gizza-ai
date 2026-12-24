import { test, expect } from './fixtures';

const url = '/tools/sales-tax-calc/';
const out = '#tool-output';

// calculatorsoup.com (2026-12-24): $858 with 7.25% sales tax is $800 + $58.
test('sales-tax-calc: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-amount', '$858');
  await expect(page.locator(out)).toHaveText('');
  await page.selectOption('#in-mode', 'remove');
  await page.fill('#in-rate', '7.25');
  await expect(page.locator(out)).toContainText('Net (without tax): $800.00', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      '$858.00 including 7.25% tax is $800.00 without tax',
      '',
      'Net (without tax): $800.00',
      'Tax (7.25%): $58.00',
      'Gross (with tax): $858.00',
      '',
      'Calculation: tax = 858 × 7.25 ÷ (100 + 7.25) = 58',
    ].join('\n'),
  );
});

// Python decimal: 1985.5 × 14.975% = 297.328625.
test('sales-tax-calc: deep link with every field', async ({ page }) => {
  const query = new URLSearchParams({ amount: '1.985,50 €', rate: '5% + 9,975%', mode: 'add', rounding: 'up', decimals: '3' });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('Tax (14.975%): 297.329 €', { timeout: 15000 });
  await expect(result).toContainText('Gross (with tax): 2282.829 €');
  await expect(result).toContainText('of which 9.975%: 198.054 €');
});

test('sales-tax-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool sales-tax-calc \"49.99\" 'rate=20'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Gross (with tax): 59.99', { timeout: 15000 });
});

test('sales-tax-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Add 20% VAT to £100', 'Gross (with tax): £120.00'],
    ['Take 20% VAT out of £180', 'Net (without tax): £150.00'],
    ['$858 with 7.25% sales tax', 'Tax (7.25%): $58.00'],
    // 49.99 × 14.975% = 7.4860025
    ['GST + QST on $49.99', 'Gross (with tax): $57.48'],
    ['Yen, rounded down', 'Tax (10%): 198 JPY'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('sales-tax-calc: each setting', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-rate', '20');
  await page.fill('#in-amount', '9.99');
  await expect(result).toContainText('Gross (with tax): 11.99', { timeout: 15000 });
  await page.selectOption('#in-mode', 'remove');
  await expect(result).toContainText('Net (without tax): 8.32');
  await expect(result).toContainText('Adding 20% to 8.32 gives 9.98 after rounding, not 9.99.');
  await page.selectOption('#in-rounding', 'down');
  await expect(result).toContainText('Net (without tax): 8.33');
  await page.selectOption('#in-mode', 'from-tax');
  await expect(result).toContainText('Net (without tax): 49.95');
  await page.selectOption('#in-mode', 'add');
  await page.selectOption('#in-rounding', 'nearest');
  for (const [decimals, text] of [
    ['3', 'Tax (20%): 1.998'],
    ['', 'Tax (20%): 2.00'],
    ['6', 'Tax (20%): 1.998000'],
    ['7', 'whole number from 0 to 6'],
    ['-1', 'whole number from 0 to 6'],
    ['1', 'decimals must be at least 2'],
  ]) {
    await page.fill('#in-decimals', decimals);
    await expect(result).toContainText(text);
  }
});

test('sales-tax-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [amount, rate, text] of [
    ['1,500', '20', '1,500 was read as 1500, with a thousands comma'],
    ['1.500', '20', 'could be 1500 or 1.500'],
    ['1.500 KWD', '5', 'Gross (with tax): 1.575 KWD'],
    ['100', '0.2', 'could mean 0.2% or 20%'],
    ['100', '0.2%', 'Tax (0.2%): 0.20'],
    ['100', '8,875', 'read as a decimal mark: 8.875%'],
    ['(50)', '20', 'could be a negative amount'],
    ['100, 200', '20', 'is not one number'],
    ['120 inc VAT', '20', 'is not a currency sign or code'],
    ['¥1000', '10', '¥ was read as yen'],
    // Python decimal: 198.00 × 8% = 15.84.
    ['¥198.00', '8', 'Gross (with tax): ¥213.84'],
    ['50 100', '19', '"50 100" could be the number 50100 or 2 amounts'],
    ['1 500 €', '20', 'Gross (with tax): 1800.00 €'],
    ['100', '0.5+0.5', 'The rates 0.5 + 0.5 could mean 0.5% + 0.5% or 50% + 50%'],
    ['100', '0.5% + 0.5%', 'Tax (1%): 1.00'],
    ['+50', '10', 'Gross (with tax): 55.00'],
    ['-50', '20', 'Gross (with tax): -60.00'],
    ['100', '-20', 'rate cannot be negative'],
    ['é', '20', 'is not an amount'],
    ['9'.repeat(101), '20', 'at most 100 characters'],
  ]) {
    await page.fill('#in-amount', amount);
    await page.fill('#in-rate', rate);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});
