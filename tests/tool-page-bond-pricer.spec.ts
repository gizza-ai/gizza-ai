import { test, expect } from './fixtures';

const url = '/tools/bond-pricer/';
const out = '#tool-output';

// Microsoft, help page of PRICE: 94.63; more digits and the durations from QuantLib 1.44.1.
test('bond-pricer: price from a yield', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-settlement', '2008-02-15');
  await page.fill('#in-maturity', '2017-11-15');
  await page.fill('#in-coupon_rate', '5.75');
  await page.fill('#in-yield_rate', '6.5');
  await expect(result).toContainText('At a yield of 6.5% the clean price is 94.6344', { timeout: 15000 });
  const text = (await result.textContent()) ?? '';
  expect(text).toContain(`                          Per 100  For 1,000.00
Clean price (quoted)    94.634362        946.34
Accrued interest         1.437500         14.38
Dirty price (paid)      96.071862        960.72
Value of 1 basis point   0.069009        0.6901

Yield to maturity       6.5% (compounded twice a year)
Effective annual yield  6.605625%
Current yield           6.076017%
Macaulay duration       7.416485 years
Modified duration       7.183036 years
Convexity               64.897745 years squared

Settlement              2008-02-15
Maturity                2017-11-15
Previous coupon date    2007-11-15
Next coupon date        2008-05-15
Days accrued            90 of 180
Days to next coupon     90
`);
  expect(text).toMatch(/2017-11-15 +9\.7500 +1,028\.75 +\d+\.\d\d$/);
});

// Microsoft, help page of YIELD: 6.5%.
test('bond-pricer: deep link, yield from a price', async ({ page }) => {
  await page.goto(`${url}?settlement=2008-02-15&maturity=2016-11-15&coupon_rate=5.75&price=95.04287`);
  const result = page.locator(out);
  await expect(result).toContainText('the yield to maturity is 6.500001%', { timeout: 15000 });
  await expect(result).toContainText('The price you entered was read per 100 of face value (clean price, without accrued interest).');
  await page.fill('#in-yield_rate', '6.5');
  await expect(result).toContainText('"Yield" and "Price" were both given. The price was used');
});

test('bond-pricer: example chip, zero-coupon bond', async ({ page }) => {
  await page.goto(url);
  await page.getByText('Zero-coupon bond, 5 years').click();
  const result = page.locator(out);
  // 100 / 1.02^10
  await expect(result).toContainText('82.034830', { timeout: 15000 });
  await expect(result).toContainText('Macaulay duration 5.000000 years');
});

test('bond-pricer: a price as an amount of money', async ({ page }) => {
  await page.goto(`${url}?maturity=10+years&coupon_rate=5&price=950`);
  const result = page.locator(out);
  await expect(result).toContainText('choose an amount for "The price is"', { timeout: 15000 });
  await page.selectOption('#in-price_type', 'clean_amount');
  await expect(result).toContainText('"Face amount": this is missing');
  await page.fill('#in-face_amount', '1000');
  await expect(result).toContainText('At a clean price of 95 per 100 of face value');
});

test('bond-pricer: input that is missing or unclear', async ({ page }) => {
  await page.goto(`${url}?maturity=2035-11-15&coupon_rate=5&yield_rate=4`);
  const result = page.locator(out);
  await expect(result).toContainText('"Settlement date": this is missing', { timeout: 15000 });
  await page.fill('#in-settlement', '03/04/2026');
  await expect(result).toContainText('could be 2026-03-04 or 2026-04-03');
  await page.fill('#in-settlement', '2026-05-15');
  await expect(result).toContainText('At a yield of 4%');
  await page.fill('#in-yield_rate', '0.5');
  await expect(result).toContainText('"Yield": "0.5" could be 0.5% or 50%');
  await page.fill('#in-yield_rate', '0.04');
  await expect(result).toContainText('"Yield": "0.04" was read as 4%');
});

// Excel 2010 counts 31 days here (COUPDAYBS in testdata/coupdaysbs.test of fsprojects/ExcelFinancialFunctions);
// 105.426631 with 30 days is from a Python program with the published 30/360 US rule.
test('bond-pricer: day 31 after the end of February', async ({ page }) => {
  await page.goto(`${url}?settlement=2024-03-31&maturity=2030-08-31&coupon_rate=6&yield_rate=5`);
  const result = page.locator(out);
  await expect(result).toContainText('Clean price (quoted) 105.424496', { timeout: 15000 });
  await expect(result).toContainText('Days accrued 31 of 180');
  await expect(result).toContainText('With 30 days the accrued interest would be 0.5 and the clean price would be 105.426631 per 100.');
});

// 103 / (1 + 1/180 * 0.025) - 3.05, and (103 / 103.05 - 1) * 360 for the yield.
test('bond-pricer: the last payment is tomorrow', async ({ page }) => {
  await page.goto(`${url}?settlement=2030-08-30&maturity=2030-08-31&coupon_rate=6&yield_rate=5&day_count=actual_360`);
  const result = page.locator(out);
  await expect(result).toContainText('Clean price (quoted) 99.935696', { timeout: 15000 });
  await expect(result).toContainText('Macaulay duration 0.002778 years');
  await expect(result).toContainText('Days to next coupon 1');
  await page.fill('#in-yield_rate', '');
  await page.fill('#in-price', '100');
  await expect(result).toContainText('the yield to maturity is -17.467249%');
});

test('bond-pricer: exponents, and a maturity in days', async ({ page }) => {
  await page.goto(`${url}?maturity=90+days&coupon_rate=5&yield_rate=5&face_amount=1e5`);
  const result = page.locator(out);
  await expect(result).toContainText('"Maturity": "90 days" is a time in days or weeks', { timeout: 15000 });
  await page.fill('#in-maturity', '3 years');
  await expect(result).toContainText('For 100,000.00');
});
