import { test, expect, fillLarge } from './fixtures';

const url = '/tools/dca-calc/';
const out = '#tool-output';

// Microsoft's help page for FV, example 2: 12 payments of 1000 at 12%/12 give 12,682.50.
test('dca-calc: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-duration', '12');
  await page.selectOption('#in-duration_unit', 'months');
  await page.fill('#in-annual_return', '12');
  await page.selectOption('#in-return_type', 'nominal');
  await page.selectOption('#in-timing', 'end');
  await expect(result).toHaveText('');
  await page.fill('#in-amount', '1000');
  await expect(result).toContainText('Regular investing: 12,682.50', { timeout: 15000 });
  expect(await result.textContent()).toContain('- You invest 1,000 at the end of every month, 12 times: 12,000\n- Gain: 682.50 (5.69% of what you invested)\n');
  await expect(result).toContainText('That is an assumption, not a finding');
});

// calculate.co.nz: 60,000 over 12 months at 7%, 2.35% on waiting cash: 62,910.99 and 64,200.
test('dca-calc: deep link with a total and waiting money', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ amount: '$60000', amount_is: 'total', duration: '12', duration_unit: 'months', annual_return: '7', cash_return: '2.35' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Regular investing: $62,910.99', { timeout: 15000 });
  await expect(result).toContainText('on the first day: $64,200');
  await expect(result).toContainText('$1,289.01 more than regular investing');
});

// empower.com: 200 at 20, 16, 25 and 20 buys 40.5 shares; average price 20.25, cost 19.75.
test('dca-calc: price list', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-amount', '200');
  await page.fill('#in-prices', '20\n16\n25\n20');
  await expect(result).toContainText('Average cost per share at your prices: 19.7531', { timeout: 15000 });
  await expect(result).toContainText('Shares bought: 40.5');
  await expect(result).toContainText('Average price: 20.25');
  expect(await result.textContent()).toContain('\n  2     16  12.5000     22.5000\n');
  await page.uncheck('#in-show_table');
  await expect(result).not.toContainText('All shares');
  await page.fill('#in-current_price', '30');
  await expect(result).toContainText('Value at the current price, 30');
  await expect(result).toContainText('Regular investing: 1,215.');
});

// Python, decimal arithmetic with 50 digits: 100 a week for 10 years at 7%: 74,380.14.
test('dca-calc: every frequency', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ amount: '100', duration: '10', annual_return: '7' })}`);
  const result = page.locator(out);
  for (const [frequency, text] of [
    ['weekly', 'Regular investing: 74,380.14'],
    ['every_two_weeks', '260 times: 26,000'],
    ['monthly', '120 times: 12,000'],
    ['quarterly', '40 times: 4,000'],
    ['annually', '10 times: 1,000'],
  ]) {
    await page.selectOption('#in-frequency', frequency);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.selectOption('#in-duration_unit', 'purchases');
  await expect(result).toContainText('10 times: 1,000');
});

test('dca-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ amount: '1,500', duration: '10', annual_return: '7', prices: '20\n16' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('1,500 was read as 1500, with a thousands comma', { timeout: 15000 });
  for (const [field, value, message] of [
    ['amount', '1.500', 'could be 1500 or 1.500'],
    ['annual_return', '0.07', '"Assumed return per year": "0.07" could be 0.07% or 7%'],
    ['duration', '18 months', 'Set "Duration is in" to months'],
    ['prices', '20,16', 'could be one price or several'],
    ['prices', '2024-01-15 20\n2024-02-15 16', 'contains a date'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
    await input.fill(before);
    await expect(result).toContainText('Regular investing');
  }
});

// Python, decimal arithmetic with 50 digits: 86,009.44.
test('dca-calc: only an amount uses the stated defaults', async ({ page }) => {
  await page.goto(`${url}?amount=500`);
  const result = page.locator(out);
  await expect(result).toContainText('Regular investing: 86,009.44', { timeout: 15000 });
  await expect(result).toContainText('Duration is not set, so 10 years are used');
  await expect(result).toContainText('"Assumed return per year" is not set, so 7% a year is assumed');
});

test('dca-calc: longest price list', async ({ page }) => {
  await page.goto(`${url}?amount=100`);
  const result = page.locator(out);
  await fillLarge(page, '#in-prices', '20.5\n'.repeat(1000));
  await expect(result).toContainText('each of 1,000 prices: 100,000', { timeout: 15000 });
  await fillLarge(page, '#in-prices', '20.5\n'.repeat(1001));
  await expect(result).toContainText('At most 1000 are possible', { timeout: 15000 });
});

test('dca-calc: example chips give the results on the page', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['$500 a month for 10 years', 'Regular investing: $86,009.44'],
    ['$60,000 spread over 12 months', 'Regular investing: $62,910.99'],
    ['Average cost from prices', 'Average cost per share at your prices: $19.7531'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
