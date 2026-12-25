import { test, expect, fillLarge } from './fixtures';

const url = '/tools/xirr-calculator/';
const out = '#tool-output';
const wait = { timeout: 15000 };

// The example on Microsoft's page for XIRR: 37.34%.
test('xirr-calculator: exact result for a pasted table', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-date_format')).toHaveValue('auto');
  await expect(result).toHaveText('');
  await page.fill('#in-cash_flows', 'Values\tDates\n-10,000\t2008-01-01\n2,750\t2008-03-01\n4,250\t2008-10-30\n3,250\t2009-02-15\n2,750\t2009-04-01');
  await expect(result).toContainText('37.34%', wait);
  expect(await result.textContent()).toBe(
    'XIRR: 37.34% per year\nAt that rate over the whole time: 48.64%\n\n- Paid in: 10,000\n- Received: 13,000\n- Net gain: 3,000\n- Time: 2008-01-01 to 2009-04-01 (456 days)\n- Cash flows: 5',
  );
});

// dqydj.com/xirr-calculator: 18.21%.
test('xirr-calculator: deep link with a date order', async ({ page }) => {
  const cash_flows = '7/8/2016, -100000\n7/8/2018, 50000\n7/8/2019, 30000\n7/8/2020, -20000\n7/8/2021, 130000';
  await page.goto(`${url}?${new URLSearchParams({ cash_flows, date_format: 'month_first' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('XIRR: 18.21% per year\n', wait);
  await expect(result).toContainText('Time: 2016-07-08 to 2021-07-08');
  await page.selectOption('#in-date_format', 'day_first');
  await expect(result).toContainText('Time: 2016-08-07 to 2021-08-07');
  await page.selectOption('#in-date_format', 'auto');
  await expect(result).toContainText('7/8/2016 could be 2016-08-07 or 2016-07-08. Choose the order under "Dates such as 03/04/2024"');
});

test('xirr-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [flows, message] of [
    ['2024-01-31 -1.500\n2025-01-31 1600', '1.500 could be 1500 or 1.500'],
    ['2024-01-31 - 500\n2025-01-31 600', 'a dash between the date and the amount'],
    ['2024-01-31, -12,5\n2025-01-31, 20', 'a decimal comma or two columns'],
    ['03/04/2024 -100\n25/06/2025 110', 'So 03/04/2024 is 2024-04-03'],
    ['2024-01-31 (500)\n2025-01-31 600', 'brackets were read as negative'],
    ['2024-01-31 500\n2025-01-31 600', 'Put a minus in front of the money you paid in'],
    ['2024-01-31 -500\n2025-01-31 0', 'the return is -100%'],
    ['2023-02-29 -500\n2025-01-31 600', 'does not exist'],
  ]) {
    await page.fill('#in-cash_flows', flows);
    await expect(result).toContainText(message, wait);
  }
});

test('xirr-calculator: 2,000 cash flows, one more is refused', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const lines = Array.from({ length: 2001 }, (_, i) => `${new Date(Date.UTC(2000, 0, 1 + i)).toISOString().slice(0, 10)}, ${i % 2 ? 101 : -100}`);
  await fillLarge(page, '#in-cash_flows', lines.slice(0, 2000).join('\n'));
  await expect(result).toContainText('Cash flows: 2,000', wait);
  await fillLarge(page, '#in-cash_flows', lines.join('\n'));
  await expect(result).toContainText('more than 2000 cash flows', wait);
});

// The page prints a link as an example; it must work as it is.
test('xirr-calculator: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/xirr-calculator/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('XIRR: 10.26% per year\nAt that rate over the whole time: 21.12%', wait);
});

// The savings plan with Python mpmath: 8.52638%.
test('xirr-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Investment with a withdrawal', 'XIRR: 10.26% per year\nAt that rate over the whole time: 21.12%\n\n- Paid in: 15,000\n- Received: 17,750\n- Net gain: 2,750'],
    ['Monthly savings plan', 'XIRR: 8.53% per year'],
    ["Excel's own example", 'XIRR: 37.34% per year'],
    ['Two rates fit', 'Several rates bring these cash flows to zero: 10.00%, 20.00%'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, wait);
    await expect(result).not.toHaveClass(/error/);
  }
});
