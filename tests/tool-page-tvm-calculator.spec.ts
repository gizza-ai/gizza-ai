import { test, expect } from './fixtures';

const url = '/tools/tvm-calculator/';
const out = '#tool-output';

// numpy-financial 1.0.0: pmt(0.06 / 12, 360, 200000) = -1199.101050305518
test('tvm-calculator: payment of a loan', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.selectOption('#in-mode', 'loan');
  await page.fill('#in-periods', '30 years');
  await expect(result).toContainText('Still to enter: I/Y and an amount of money.', { timeout: 15000 });
  await page.fill('#in-rate', '6%');
  await page.fill('#in-present_value', '200,000');
  await expect(result).toContainText('PMT is -1,199.10: you pay 1,199.10 every month');
  const text = (await result.textContent()) ?? '';
  expect(text).toContain(`  N    payments              360  30 years
  I/Y  rate per year          6%  0.5% per month
  PV   present value  200,000.00  you receive at the start
> PMT  payment         -1,199.10  you pay every month
  FV   future value         0.00

Payments are made   at the end of each period
Total of payments   431,676.38 (360 × 1,199.10105031)
Total you pay       431,676.38
Total you receive   200,000.00
Interest you pay    231,676.38
Effective rate      6.167781% a year
`);
});

// numpy-financial 1.0.0: fv(0.05 / 12, 120, -200, -10000) = 47526.55
test('tvm-calculator: deep link, future value with signs', async ({ page }) => {
  await page.goto(`${url}?solve_for=future_value&periods=120&rate=5&present_value=-10000&payment=-200`);
  const result = page.locator(out);
  await expect(result).toContainText('FV is 47,526.55: you receive 47,526.55 after 10 years.', { timeout: 15000 });
  await expect(page.locator('#in-solve_for')).toHaveValue('future_value');
});

// numpy-financial 1.0.0: rate(60, -400, 20000, 0) × 1200 = 7.420096; nper(0.07 / 12, -500, 0, 100000) = 132.9331
test('tvm-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByText('Rate of a loan').click();
  await expect(result).toContainText('I/Y is 7.420096% a year (0.618341% per month).', { timeout: 15000 });
  await page.getByText('How long to save 100,000', { exact: true }).click();
  await expect(result).toContainText('N is 132.9331 (11.08 years): 132 full payments of 500.00 and a last one of 427.68.');
});

// numpy-financial 1.0.0: pv(0.04, 10, -1000, 0, 'end' and 'begin'); Olivier, Business Math, example 13.4.1: 494.398328
test('tvm-calculator: timing and compounding', async ({ page }) => {
  await page.goto(`${url}?solve_for=present_value&periods=10&rate=4&payment=-1000&payments_per_year=1`);
  const result = page.locator(out);
  await expect(result).toContainText('PV is 8,110.90', { timeout: 15000 });
  await page.selectOption('#in-timing', 'begin');
  await expect(result).toContainText('PV is 8,435.33');
  await page.goto(`${url}?solve_for=payment&mode=loan&periods=25+years&rate=5.29&present_value=358726.15&payments_per_year=52&compounds_per_year=2`);
  await expect(result).toContainText('PMT is -494.40: you pay 494.40 every week', { timeout: 15000 });
});

test('tvm-calculator: unclear input and no solution', async ({ page }) => {
  await page.goto(`${url}?solve_for=rate&periods=60&present_value=20000&payment=400`);
  const result = page.locator(out);
  await expect(result).toContainText('No rate fits, because PV and PMT have the same sign', { timeout: 15000 });
  await page.selectOption('#in-mode', 'loan');
  await expect(result).toContainText('I/Y is 7.420096% a year');
  await page.selectOption('#in-solve_for', 'payment');
  await page.fill('#in-payment', '');
  await page.fill('#in-rate', '0.05');
  await expect(result).toContainText('I/Y: "0.05" could mean 0.05% or 5%.');
  // A thousands comma that was left out: 2000 or 2,000,000
  await page.fill('#in-rate', '6');
  await page.fill('#in-present_value', '2000,000');
  await expect(result).toContainText('"2000,000" could mean 2000 or 2000000');
  await page.fill('#in-present_value', '200,00');
  await expect(result).toContainText('"200,00" was read as 200, with the comma as the decimal mark.');
  // The interest of the first month is 100000 × 6% / 12 = 500.
  await page.goto(`${url}?solve_for=periods&mode=loan&rate=6&present_value=100000&payment=400`);
  await expect(result).toContainText('PMT must be above 500.00', { timeout: 15000 });
});
