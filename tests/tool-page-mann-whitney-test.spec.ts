import { test, expect, fillLarge } from './fixtures';

// Expected values: scipy.stats.mannwhitneyu of SciPy 1.18.1, and wilcox.test of R 4.6.0 for
// exact p-values with ties, run on the same numbers.
const url = '/tools/mann-whitney-test/';
const out = '#tool-output';

test('mann-whitney-test: exact text for two samples', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-data', '19, 22, 16, 29, 24');
  await expect(page.locator(out)).toContainText('There is only one sample in data', { timeout: 15000 });
  await page.fill('#in-data2', '20, 11, 17, 12');
  await expect(page.locator(out)).toContainText('U = 17');
  expect(await page.locator(out).textContent()).toBe(
    'U = 17, p = 0.1111 (two-sided; exact distribution of U)\n' +
      'Not significant at alpha = 0.05: no clear difference between Sample 1 and Sample 2 was found. This does not show that they are the same.\n\n' +
      "U statistic\nU = 17 for Sample 1 (first sample: SciPy's statistic, W in R)\nU = 3 for Sample 2 (second sample)\nSmaller U, for tables in textbooks: 3\n\n" +
      'Samples\nSample 1: n = 5, median 22, rank sum 32, mean rank 6.4\nSample 2: n = 4, median 14.5, rank sum 13, mean rank 3.25\n\n' +
      'Effect size\nRank-biserial correlation r = 0.7 (from -1 to 1; above 0 if Sample 1 tends to be larger)\nSample 1 has the larger value in 17 of 20 pairs (85%)\n\n' +
      'Normal approximation\nz = 1.592, p = 0.1113, with a continuity correction of 0.5\n\n' +
      'Ranks, from the lowest value (rank 1); ties get their average rank\nSample 1: 19 (5), 22 (7), 16 (3), 29 (9), 24 (8)\nSample 2: 20 (6), 11 (1), 17 (4), 12 (2)',
  );
});

test('mann-whitney-test: deep link with every parameter', async ({ page }) => {
  await page.goto(`${url}?data=19,22,16,29,24&data2=20,11,17,12&alternative=two_sided&method=asymptotic&continuity=false&alpha=0.1&layout=auto&comma=auto`);
  await expect(page.locator(out)).toContainText('p = 0.08641 (two-sided; normal approximation, without continuity correction)', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Significant at alpha = 0.1: Sample 1 tends to have larger values');
  await expect(page.locator('#in-continuity')).not.toBeChecked();
  await expect(page.locator('#in-method')).toHaveValue('asymptotic');
});

test('mann-whitney-test: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('U = 17, p = 0.1111', { timeout: 15000 });
});

test('mann-whitney-test: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Two samples', 'U = 17, p = 0.1111'],
    ['Ratings with ties', 'U = 2, p = 0.01082'],
    // SciPy 1.18.1: U = 0, p = 2/126.
    ['Table with decimal commas', 'U = 0, p = 0.01587'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('mann-whitney-test: tables in the first field', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [data, text] of [
    // By hand: 1 of 252 on each side.
    ['1 2 3 4 5\n6 7 8 9 10', 'U = 0, p = 0.007937'],
    ['A\tB\n5\t6\n7\t\n\t9', 'B: n = 2, median 7.5'],
    ['group,value\nA,5\nB,6\nA,7\nB,9', 'A: n = 2, median 6'],
    ['before,after\n5,6\n7,8\n6,9', 'Wilcoxon signed-rank test'],
    ['3 3 3\n3 3 3', 'All values are equal'],
  ]) {
    await page.fill('#in-data', data);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});

test('mann-whitney-test: unclear input and mistakes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [data, text] of [
    ['A,1\nB,2\nC,3', 'There are 3 groups: A, B, C.'],
    ['1 2\n3 4', 'by line or by column'],
    ['1,23\n1,25\n2,30\n2,31', 'group codes'],
    ['1,5 2,5 3,5\n4,5 5,5 6,5', 'set comma to decimal'],
    ['5,NA\n6,7\n8,9', 'Leave missing values out'],
  ]) {
    await page.fill('#in-data', data);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.selectOption('#in-layout', 'lines');
  await page.fill('#in-data', '1 2\n3 4');
  await expect(result).toContainText('U = 0, p = 0.3333');
  await page.fill('#in-alpha', '0,1');
  await expect(result).toContainText('alpha must be a number from 0.0001 to 0.5');
  await page.fill('#in-alpha', '');
  await page.fill('#in-data', '');
  await expect(result).toHaveText('');
});

test('mann-whitney-test: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const list = (from: number, n: number) => Array.from({ length: n }, (_, i) => from + i).join('\n');
  await fillLarge(page, '#in-data', list(0, 5000));
  await fillLarge(page, '#in-data2', list(5000, 5000));
  await expect(result).toContainText('U = 0, p < 1e-300', { timeout: 30000 });
  await fillLarge(page, '#in-data', list(0, 5001));
  await expect(result).toContainText('Sample 1 has 5001 numbers', { timeout: 30000 });
});
