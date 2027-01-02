import { test, expect, fillLarge } from './fixtures';

const url = '/tools/correlation-calculator/';
const out = '#tool-output';
const link = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;

// scipy 1.18.1; the exact p of Spearman is counted over all 8! orders.
const expected =
  "Pearson's r = 0.896421\n  r² = 0.803571\n  two-sided p = 0.00256677 (t = 4.95434, 6 degrees of freedom)\n  95% confidence interval = 0.520609 to 0.981253 (Fisher z)\n" +
  "Spearman's rho = 0.880952\n  two-sided p = 0.00385032 (t approximation)\n  two-sided p = 0.00724206 (exact, from all orders of the ranks)\n" +
  "Kendall's tau-b = 0.714286\n  two-sided p = 0.0141369 (exact)\nPairs (n) = 8\n";

test('correlation-calculator: pasted columns with headings and missing cells', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-data', 'Dose\tEffect\n1\t2\n2\t1\n3\t4\n4\t3\n\t5\n5\t7\n6\t8\n7\t6\n9\tn/a\n8\t9');
  await expect(result).toContainText('Pairs (n) = 8', { timeout: 15000 });
  const text = (await result.textContent())!;
  expect(text.startsWith(expected)).toBe(true);
  expect(text).toContain('2 of 10 rows were left out, because a cell is missing or not a number: line 6 (x: empty); line 10 (y: “n/a”).');
  expect(text).toContain('x is “Dose”, y is “Effect”.');
  const plot = page.locator('.correlation-plot img');
  await expect(plot).toBeVisible();
  await expect(plot).toHaveAttribute('alt', /Effect against Dose: r = 0\.896421, n = 8/);
  expect(await plot.evaluate((i: HTMLImageElement) => i.naturalWidth)).toBeGreaterThan(0);
  await expect(page.locator('.correlation-plot a')).toHaveAttribute('download', 'correlation-scatter-plot.svg');
});

test('correlation-calculator: lists from a link, and another confidence level', async ({ page }) => {
  const result = page.locator(out);
  await page.goto(link({ x: '1 2 3 4 5 6 7 8', y: '2 1 4 3 7 8 6 9' }));
  await expect(result).toContainText('Pairs (n) = 8', { timeout: 15000 });
  expect((await result.textContent())!.startsWith(expected)).toBe(true);
  await page.goto(link({ x: '1 2 3 4 5 6 7 8', y: '2 1 4 3 7 8 6 9', confidence: '90' }));
  await expect(result).toContainText('90% confidence interval = 0.615729 to 0.975225', { timeout: 15000 });
  // Anscombe's third set; scipy without the outlier
  await page.goto(link({ x: '10 8 13 9 11 14 6 4 12 7 5', y: '7.46 6.77 12.74 7.11 7.81 8.84 6.08 5.39 8.15 6.42 5.73' }));
  await expect(result).toContainText('without x = 13, y = 12.74 (pair 3), r = 0.999997 instead of 0.816287', { timeout: 15000 });
});

test('correlation-calculator: a label with a number and a remark cost no pair', async ({ page }) => {
  const result = page.locator(out);
  // scipy 1.18.1 with all pairs: 0.9831137185 and 0.7745966692
  await page.goto(link({ x: 'Heights in 2020: 150, 160, 170, 180', y: '50,58,65,80' }));
  await expect(result).toContainText("Pearson's r = 0.983114", { timeout: 15000 });
  await expect(result).toContainText('Pairs (n) = 4');
  await page.goto(link({ x: '1,2,3,4,5', y: '2,4,5,4,5 # second run' }));
  await expect(result).toContainText("Pearson's r = 0.774597", { timeout: 15000 });
  await expect(result).toContainText('Pairs (n) = 5');
});

test('correlation-calculator: a long column with one very wide row is refused quickly', async ({ page }) => {
  await page.goto(url);
  // Straight into the page's WASM: Chromium itself needs minutes to lay out 250,000 lines in any
  // textarea. The calculation took 83 s before.
  const { message, ms } = await page.evaluate(async (base) => {
    const wasm = await import(`${base}gizza_ai_correlation_calculator_web.js`);
    await wasm.default();
    const data = '1\n'.repeat(249_999) + Array(249_999).fill('1').join(' ');
    const start = performance.now();
    try {
      return { message: wasm.run(data, '', '', 95) as string, ms: 0 };
    } catch (e) {
      return { message: String(e), ms: performance.now() - start };
    }
  }, url);
  expect(message).toContain('Most lines have only one value, but not all: line 250000 has 249999');
  expect(ms).toBeLessThan(10_000);
  // The same shape through the form
  await fillLarge(page, '#in-data', '1\n'.repeat(2_000) + Array(400_000).fill('1').join(' '));
  await expect(page.locator(out)).toContainText('line 2001 has 400000', { timeout: 15000 });
});

test('correlation-calculator: the link shown on the page works', async ({ page }) => {
  await page.goto(url);
  const example = page.locator('.tool-cli-code').nth(1);
  await expect(example).toContainText('y=2%201');
  await page.goto(url + '?' + (await example.textContent())!.trim().split('?')[1]);
  await expect(page.locator(out)).toContainText("Pearson's r = 0.6", { timeout: 15000 });
});

test('correlation-calculator: wrong and unclear input is refused with advice', async ({ page }) => {
  const result = page.locator(out);
  for (const [params, message] of [
    [{ data: '5,1\n5,2\n5,3' }, 'All values of x are 5'],
    [{ data: '1,5 200\n2,5 300\n3,5 250' }, 'Write a semicolon between x and y'],
    [{ data: '1,034;2\n2;3\n3,876;4' }, 'can mean 1.034 or 1034'],
    [{ x: 'about 1, 2, 3, 4, 5', y: '2,4,5,4,5' }, 'Write only the number'],
    [{ x: '1 2 3 4', y: '1 2 3' }, 'x has 4 values and y has 3'],
    [{ data: '1,2\n2,3\n3,5', confidence: '0.95' }, 'Write 95 for 95%'],
  ] as [Record<string, string>, string][]) {
    await page.goto(link(params));
    await expect(result).toHaveClass(/error/, { timeout: 15000 });
    await expect(result).toContainText(message);
    await expect(page.locator('.correlation-plot')).toBeHidden();
  }
});
