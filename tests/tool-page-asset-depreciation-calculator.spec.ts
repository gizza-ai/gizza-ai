import { test, expect } from './fixtures';

const url = '/tools/asset-depreciation-calculator/';
const out = '#tool-output';

// Microsoft, help page of SLN: SLN(30000, 7500, 10) = 2,250.
test('asset-depreciation-calculator: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-salvage_value', '7500');
  await page.fill('#in-useful_life', '3');
  await page.fill('#in-start_year', '2026');
  await page.fill('#in-cost', '30000');
  await expect(result).toContainText('Straight line', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    `Straight line: 7,500.00 in year 1 (2026), 22,500.00 in total over 3 years. The book value at the end is 7,500.00, the salvage value.

Cost: 30,000.00
Salvage value: 7,500.00
To depreciate: 22,500.00
Rate: 33.3333% of the cost minus the salvage value per year (7,500.00)

Year  Depreciation  Accumulated  Book value  Rate
2026      7,500.00     7,500.00   22,500.00  33.3333%
2027      7,500.00    15,000.00   15,000.00  33.3333%
2028      7,500.00    22,500.00    7,500.00  33.3333%`,
  );
  await page.fill('#in-useful_life', '10');
  await expect(result).toContainText('Straight line: 2,250.00 in year 1 (2026)');
});

// Microsoft, help page of DB: DB(1000000, 100000, 6, 1, 7) = 186,083.33 and, for period 7, 15,845.10.
test('asset-depreciation-calculator: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ cost: '1000000', salvage_value: '10%', useful_life: '6', method: 'excel_db', first_year_months: '7' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('186,083.33', { timeout: 15000 });
  await expect(result).toContainText('15,845.10');
  await expect(result).toContainText('"Salvage value": 10% was read as a percentage of the cost: 100,000.00');
});

test('asset-depreciation-calculator: the method decides which fields are shown', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-factor')).toBeHidden();
  await expect(page.locator('#in-recovery_period')).toBeHidden();
  await expect(page.locator('label[for="in-recovery_period"]')).toBeHidden();
  await expect(page.locator('#in-switch_to_straight_line')).toBeHidden();
  await page.fill('#in-cost', '10000');
  await expect(result).toContainText('"Useful life" was not given, so 10 years were used', { timeout: 15000 });
  await page.fill('#in-useful_life', '5');
  await page.selectOption('#in-method', 'declining_balance');
  await expect(page.locator('#in-factor')).toBeVisible();
  await expect(result).toContainText('777.60 is not depreciated');
  await expect(result).toContainText('Tick "Switch to straight line"');
  await page.check('#in-switch_to_straight_line');
  await expect(result).toContainText('Straight line is used from year 4 on');
  await expect(result).toContainText('1,080.00');
  await page.fill('#in-factor', '20%');
  await expect(result).toContainText('"Factor": "20%" looks like a yearly rate');
  await page.fill('#in-factor', '');
  await page.uncheck('#in-switch_to_straight_line');
  await page.selectOption('#in-method', 'macrs');
  await expect(page.locator('#in-factor')).toBeHidden();
  await expect(page.locator('#in-useful_life')).toBeVisible(); // still filled in
  await expect(result).toContainText('"Recovery period": the MACRS method needs it');
  await page.fill('#in-recovery_period', '5');
  // IRS Publication 946, Table A-1
  await expect(result).toContainText('19.20%');
  await expect(result).toContainText('Not used by this method: "Useful life"');
});

test('asset-depreciation-calculator: errors say what to do', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-useful_life', '5');
  await page.fill('#in-cost', '1.500');
  await expect(result).toContainText('"Cost": "1.500" could be 1500 or 1.5.', { timeout: 15000 });
  await page.fill('#in-cost', '1500');
  await page.fill('#in-salvage_value', '2000');
  await expect(result).toContainText('2,000.00 is more than the cost of 1,500.00');
  await page.fill('#in-salvage_value', '');
  await page.fill('#in-first_year_months', 'July');
  await expect(result).toContainText('"Months in use in the first year": "July" could not be read');
  await page.fill('#in-first_year_months', '');
  await page.fill('#in-useful_life', '5.5');
  await page.selectOption('#in-method', 'sum_of_years_digits');
  await expect(result).toContainText('5.5 years is not a whole number of years');
});

test('asset-depreciation-calculator: every example runs', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Straight line', '2,250.00 in year 1'],
    ['Double-declining balance', 'the calculated 64.42 was cut to 22.12'],
    ["Sum of the years' digits, from July", 'in total over 11 years'],
    ['Delivery van by mileage', '0.2 per unit'],
    ['MACRS, 7-year property', '2,449.00'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await expect(page.locator('#in-units_per_year')).toBeHidden();
});
