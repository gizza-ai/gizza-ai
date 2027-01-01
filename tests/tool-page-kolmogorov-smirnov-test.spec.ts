import { test, expect, fillLarge } from './fixtures';

// Expected values: scipy.stats.ks_2samp and kstest of SciPy 1.18.1, and R 4.6.0 (ks.test and
// nortest::lillie.test), run on the same numbers.
const url = '/tools/kolmogorov-smirnov-test/';
const out = '#tool-output';
// PlantGrowth in R: groups ctrl and trt2.
const ctrl = '4.17, 5.58, 5.18, 6.11, 4.5, 4.61, 5.17, 4.53, 5.33, 5.14';
const trt2 = '6.31, 5.12, 5.54, 5.5, 5.37, 5.29, 4.92, 6.15, 5.8, 5.26';

test('kolmogorov-smirnov-test: exact text for two samples', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('#in-compare_to')).toHaveValue('sample');
  await page.fill('#in-data', ctrl);
  await expect(page.locator(out)).toContainText('data2 is empty', { timeout: 15000 });
  await page.fill('#in-data2', trt2);
  await expect(page.locator(out)).toContainText('D = 0.5');
  expect(await page.locator(out).textContent()).toBe(
    'Not significant at alpha = 0.05: the data does not show that the distributions differ. That does not prove that they are the same (D = 0.5, p = 0.1678).\n\n' +
      'D = 0.5\nFirst reached at x = 5.18: 70% of sample 1 and 20% of sample 2 are at or below it.\np = 0.167821\n' +
      "Exact: all orders of the pooled values are counted, as in SciPy's ks_2samp.\n\n" +
      'Hypotheses\nTested: Both samples come from the same distribution.\nAlternative: The two samples come from different distributions.\n\n' +
      'Data\nSample 1: n = 10, min 4.17, median 5.155, max 6.11, mean 5.032, sd 0.583091\n' +
      'Sample 2: n = 10, min 4.92, median 5.435, max 6.31, mean 5.526, sd 0.442573\n' +
      'In both samples, a point is the decimal mark.',
  );
});

test('kolmogorov-smirnov-test: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Two samples', 'p = 0.167821'],
    ['Is my data normal?', 'D = 0.0933873'],
    ['Known normal distribution', 'p = 0.213166'],
    ['Waiting times, exponential', 'p = 0.97307'],
    ['Random numbers, uniform', 'p = 0.435128'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
  await page.getByRole('button', { name: 'Is my data normal?', exact: true }).click();
  await expect(page.locator(out)).toContainText('p = 0.724196');
  await expect(page.locator(out)).toContainText('Lilliefors');
});

test('kolmogorov-smirnov-test: only the fields of the comparison are shown', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-data', '12.1, 9.8, 14.3, 11.0, 10.4, 13.7, 8.9, 12.6');
  await expect(page.locator('#in-data2')).toBeVisible();
  await expect(page.locator('#in-mean')).toBeHidden();
  await page.selectOption('#in-compare_to', 'normal');
  await expect(page.locator('#in-data2')).toBeHidden();
  await expect(page.locator(out)).toContainText('enter both mean and sd', { timeout: 15000 });
  await page.fill('#in-mean', '10');
  await page.fill('#in-sd', '1,5');
  await expect(page.locator(out)).toContainText('Use a decimal point');
  await page.fill('#in-sd', '2');
  await expect(page.locator(out)).toContainText('p = 0.213166');
  await page.selectOption('#in-alternative', 'data_larger');
  await expect(page.locator(out)).toContainText('p = 0.106631');
  await page.selectOption('#in-alternative', 'data_smaller');
  await expect(page.locator(out)).toContainText('p = 0.982395');
  await page.selectOption('#in-alternative', 'two_sided');
  await page.selectOption('#in-method', 'asymptotic');
  await expect(page.locator(out)).toContainText('p = 0.271252');
  await page.selectOption('#in-method', 'exact');
  await page.selectOption('#in-compare_to', 'estimated_normal');
  await expect(page.locator('#in-mean')).toBeHidden();
  await expect(page.locator(out)).toContainText('p = 0.973676');
  // The values of another comparison are not carried over.
  await page.selectOption('#in-compare_to', 'uniform');
  await expect(page.locator('#in-sd')).toBeHidden();
  await expect(page.locator(out)).toContainText('enter both min and max');
  await page.selectOption('#in-compare_to', 'normal');
  await expect(page.locator('#in-sd')).toHaveValue('2');
  await expect(page.locator(out)).toContainText('p = 0.213166');
});

test('kolmogorov-smirnov-test: deep link with other values', async ({ page }) => {
  const query = new URLSearchParams({ data: '1,5 2,75 3,1', compare_to: 'sample', data2: '4 5,5 6', alternative: 'data_smaller', alpha: '0.1', comma: 'decimal' });
  await page.goto(`${url}?${query}`);
  // By hand: 1 of the C(6, 3) = 20 orders.
  await expect(page.locator(out)).toContainText('Significant at alpha = 0.1: sample 1 seems to have smaller values than sample 2 (D = 1, p = 0.05).', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('a comma is the decimal mark');
});

test('kolmogorov-smirnov-test: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Lilliefors', { timeout: 15000 });
  await expect(page.locator('#in-compare_to')).toHaveValue('estimated_normal');
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('kolmogorov-smirnov-test: unclear input and ties', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-data2', '3 4 4 5 5 5 5');
  for (const [data, text] of [
    ['1,500\n2,300', '1500 (set comma to thousands)'],
    ['12% 15%', 'Write 12% as 12 or as 0.12'],
    ['1, , 3', 'there is an empty value'],
    ['1 2 2 3 3 3 4 5', 'Counted with the ties: p = 0.05905'],
  ]) {
    await page.fill('#in-data', data);
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-data', '1,500\n2,300');
  await page.selectOption('#in-comma', 'thousands');
  await expect(page.locator(out)).toContainText('min 1500');
  await page.selectOption('#in-comma', 'separator');
  await expect(page.locator(out)).toContainText('Sample 1: n = 4, min 1,');
});

test('kolmogorov-smirnov-test: limit of 10,000 numbers', async ({ page }) => {
  await page.goto(url);
  const list = (n: number) => Array.from({ length: n }, (_, i) => i).join('\n');
  await page.fill('#in-data2', '1 2 3');
  await fillLarge(page, '#in-data', list(10000));
  await expect(page.locator(out)).toContainText('n = 10000', { timeout: 30000 });
  await fillLarge(page, '#in-data', list(10001));
  await expect(page.locator(out)).toContainText('more than 10000 numbers', { timeout: 30000 });
});
