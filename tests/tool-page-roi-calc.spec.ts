import { test, expect } from './fixtures';

const url = '/tools/roi-calc/';
const out = '#tool-output';

// inchcalculator.com/roi-calculator: $15,000 to $45,000 in 10 years is 200%, 11.61% a year.
test('roi-calc: exact result, period in years by default', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-returned_is')).toHaveValue('total');
  await expect(page.locator('#in-period_unit')).toHaveValue('years');
  await page.fill('#in-cost', '$15,000');
  await expect(result).toHaveText('');
  await page.fill('#in-returned', '$45,000');
  await expect(result).toContainText('Annualized ROI: enter a holding period to see it', { timeout: 15000 });
  await page.fill('#in-period', '10');
  await expect(result).toContainText('11.61%');
  expect(await result.textContent()).toBe(
    'ROI: 200.00%\nAnnualized ROI: 11.61% per year\n\n- Profit: $30,000\n- Cost: $15,000\n- Total returned: $45,000 (3.00x the cost)\n- Held for: 10 years\n- Simple average: 20.00% per year (ROI ÷ years, without compounding)',
  );
});

// gigacalculator.com: $1,000 to $3,200 from 2023-01-01 to 2026-01-01 is 220%, 47% a year.
// Python: 1096 days, 47.309%.
test('roi-calc: deep link with dates', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ cost: '1000', returned: '3200', start_date: '2023-01-01', end_date: '2026-01-01' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('ROI: 220.00%\nAnnualized ROI: 47.31% per year', { timeout: 15000 });
  await expect(result).toContainText('Held for: 1096 days (3.0027 years), from 2023-01-01 to 2026-01-01');
  await expect(result).toContainText('For exactly 3 years');
});

// 10,000 to 12,500; Python 3 decimal with 50 digits.
test('roi-calc: every period unit', async ({ page }) => {
  await page.goto(`${url}?cost=10000&returned=2500&returned_is=profit&period=30`);
  const result = page.locator(out);
  for (const [unit, rate] of [['years', '0.75'], ['months', '9.34'], ['weeks', '47.38'], ['days', '1,410.33']]) {
    await page.selectOption('#in-period_unit', unit);
    await expect(result).toContainText(`Annualized ROI: ${rate}% per year`, { timeout: 15000 });
  }
  await page.fill('#in-period', '1 year 6 months');
  await expect(result).toContainText('Annualized ROI: 16.04% per year');
});

test('roi-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ cost: '10000', returned: '12500', period: '3' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('ROI: 25.00%', { timeout: 15000 });
  for (const [field, value, message] of [
    ['cost', '1.500', 'could be 1500 or 1.500'],
    ['cost', '1,500', '1,500 was read as 1500'],
    ['cost', '0', 'cost is 0'],
    ['returned', '2500', 'choose "Only the profit or loss"'],
    ['returned', '-2500', 'choose "Only the profit or loss"'],
    ['period', '2021', 'looks like a calendar year'],
    ['period', '18 months', 'used months, as written with the number'],
    ['period', '201', 'from 1 day to 200 years'],
    ['start_date', '2021-03-31', 'The day you sold is missing'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await input.fill(before);
    await expect(result).toContainText('ROI: 25.00%');
  }
});

// The page prints a link and a command as examples; the link must work as it is.
test('roi-calc: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/roi-calc/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('ROI: 25.00%\nAnnualized ROI: 7.72% per year', { timeout: 15000 });
});

test('roi-calc: example chips give the results on the page', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['$10,000 to $12,500 in 3 years', 'ROI: 25.00%\nAnnualized ROI: 7.72% per year'],
    ['€2,400 profit in 18 months', 'ROI: 12.00%\nAnnualized ROI: 7.85% per year'],
    ['A loss between two dates', 'ROI: -18.75%\nAnnualized ROI: -10.94% per year'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
