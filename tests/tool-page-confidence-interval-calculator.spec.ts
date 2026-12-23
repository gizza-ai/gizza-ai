import { test, expect, fillLarge } from './fixtures';

const url = '/tools/confidence-interval-calculator/';
const out = '#tool-output';

// NIST/SEMATECH e-Handbook 1.3.5.2 (ZARR13.DAT): t = 1.9723, limits 9.258242 and 9.264679.
test('confidence-interval-calculator: mean from summary statistics', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-n', '195');
  await page.fill('#in-mean', '9.261460');
  await page.fill('#in-sd', '0.022789');
  await expect(page.locator(out)).toContainText('9.258241 to 9.264679', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Critical value: t = 1.9723 with 194 degrees of freedom');
});

// scipy 1.18.1: ttest_1samp(d, 0).confidence_interval() = 12.5459476, 14.0540524
test('confidence-interval-calculator: raw data chip', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Mean from raw data' }).click();
  await expect(page.locator(out)).toContainText('95% confidence interval for the mean: 12.5459 to 14.0541', { timeout: 15000 });
});

// scipy 1.18.1 binomtest(45, 100) and statsmodels 0.15.0 proportion_confint(45, 100).
test('confidence-interval-calculator: deep link lists every proportion method', async ({ page }) => {
  await page.goto(`${url}?successes=45&n=100`);
  await expect(page.locator(out)).toContainText('for the proportion: 0.35615 (35.615%) to 0.54755 (54.755%)', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  const table = text.split('All methods:\n')[1].split('\n').map((l) => l.trim());
  expect(table).toEqual([
    'Wilson score: 0.35615 to 0.54755',
    'Wilson with continuity correction: 0.35143 to 0.55246',
    'Clopper-Pearson (exact): 0.35032 to 0.55272',
    'Agresti-Coull: 0.35613 to 0.54757',
    'Jeffreys: 0.35508 to 0.54777',
    'Wald (normal approximation): 0.35249 to 0.54751',
  ]);
});

// NIST/SEMATECH e-Handbook 7.2.4.1: 4 of 20, exact 90% interval 0.071354 to 0.401029;
// 26 of 200, one-sided 95% limit 0.09577.
test('confidence-interval-calculator: method, confidence and side', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-n', '20');
  await page.fill('#in-successes', '4');
  await page.fill('#in-confidence', '90');
  await page.selectOption('#in-proportion_method', 'clopper-pearson');
  await page.fill('#in-decimals', '4');
  await expect(page.locator(out)).toContainText('0.0714 (7.14%) to 0.4010 (40.10%)', { timeout: 15000 });
  await page.goto(`${url}?percent=13&n=200&side=lower`);
  await expect(page.locator(out)).toContainText('95% lower confidence bound for the proportion: at least 0.09577', { timeout: 15000 });
});

test('confidence-interval-calculator: chips replace each other cleanly', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Mean from statistics' }).click();
  await expect(page.locator(out)).toContainText('69.033 to 75.967', { timeout: 15000 });
  // Exact upper bound for 0 of 20: 1 - 0.05^(1/20) = 0.13911
  await page.getByRole('button', { name: '0 failures in 20 tests' }).click();
  await expect(page.locator(out)).toContainText('at most 0.1391 (13.91%)', { timeout: 15000 });
});

test('confidence-interval-calculator: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-data', '1,234 2,345');
  await expect(result).toContainText('Unclear comma in "1,234"', { timeout: 15000 });
  await page.fill('#in-data', '1 0 1 1');
  await expect(result).toContainText('Set type to proportion');
  await page.selectOption('#in-type', 'proportion');
  await expect(result).toContainText('0.7500 (75.00%), 3 of 4');
  await page.fill('#in-data', 'yes, é');
  await expect(result).toContainText('Item 2 in data, "é"');
  await page.fill('#in-data', '');
  await page.fill('#in-n', '100');
  await page.fill('#in-percent', '0.45');
  await expect(result).toContainText('Write 45 for 45%');
});

// Spaces, not line breaks: Chromium itself takes minutes to lay out 100,000 lines in a textarea.
test('confidence-interval-calculator: size limit', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-data', '1.5 2.5 '.repeat(50_000));
  await expect(page.locator(out)).toContainText('Sample size: 100000', { timeout: 15000 });
  await fillLarge(page, '#in-data', '1.5 2.5 '.repeat(50_000) + '3');
  await expect(page.locator(out)).toContainText('more than 100000 values', { timeout: 15000 });
});
