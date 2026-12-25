import { test, expect, fillLarge } from './fixtures';

const url = '/tools/probability-calc/';
const out = '#tool-output';

// Ten tosses: the coefficients 1, 10, 45, 120 over 1024.
test('probability-calc: binomial, with every direction listed', async ({ page }) => {
  await page.goto(url);
  await page.selectOption('#in-distribution', 'binomial');
  await page.fill('#in-n', '10');
  await page.fill('#in-p', '1/2');
  await page.fill('#in-x', '3');
  const result = page.locator(out);
  await expect(result).toContainText('P(X ≤ 3) = 0.171875 (17.1875%)', { timeout: 15000 });
  const text = (await result.textContent()) ?? '';
  expect(text.split('For x = 3\n')[1].split('\n\n')[0].split('\n')).toEqual([
    'P(X = 3) = 0.1171875',
    'P(X < 3) = 0.0546875',
    'P(X ≤ 3) = 0.171875',
    'P(X > 3) = 0.828125',
    'P(X ≥ 3) = 0.9453125',
  ]);
  await page.selectOption('#in-find', 'less-than');
  await expect(result).toContainText('P(X < 3) = 0.0546875 (5.46875%)');
});

// NIST/SEMATECH e-Handbook tables: t 2.228 (df 10, 0.975), chi-square 7.815 (df 3, 5%), F 3.239 (3, 16, 5%).
test('probability-calc: critical values by deep link', async ({ page }) => {
  await page.goto(`${url}?distribution=t&find=two-tailed-quantile&probability=5%25&df=10`);
  await expect(page.locator(out)).toContainText('x = -2.2281389 and 2.2281389, with 0.025 below the first', { timeout: 15000 });
  await page.goto(`${url}?distribution=chi-square&find=upper-quantile&probability=0.05&df=3`);
  await expect(page.locator(out)).toContainText('x = 7.8147279, where P(X > x) = 0.05', { timeout: 15000 });
  await page.goto(`${url}?distribution=f&find=upper-quantile&probability=0.05&df=3&df2=16`);
  await expect(page.locator(out)).toContainText('x = 3.2388715, where P(X > x) = 0.05', { timeout: 15000 });
});

// R 4.6.0: ppois(5, 4, lower = FALSE), pnorm, 2 * pt(-2.5, 24), qchisq(0.95, 3), pf(3.5, 3, 16, lower = FALSE)
test('probability-calc: example chips replace each other cleanly', async ({ page }) => {
  await page.goto(url);
  for (const [chip, answer] of [
    ['At most 3 heads', 'P(X ≤ 3) = 0.171875 (17.1875%)'],
    ['Poisson', 'P(X ≥ 6) = 0.21486961 (21.487%)'],
    ['Normal: between', 'P(85 ≤ X ≤ 115) = 0.68268949 (68.2689%)'],
    ['Two-tailed p-value of t', 'P(|X| ≥ 2.5) = 0.019654175 (1.96542%)'],
    ['Critical chi-square', 'x = 7.8147279, where P(X > x) = 0.05'],
    ['p-value of an F test', 'P(X ≥ 3.5) = 0.040052541 (4.00525%)'],
  ]) {
    await page.getByRole('button', { name: chip }).click();
    await expect(page.locator(out)).toContainText(answer, { timeout: 15000 });
    await expect(page.locator(out)).not.toHaveClass(/error/);
  }
});

test('probability-calc: only the fields in use are shown, and hidden ones are ignored', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('#in-n')).toBeHidden({ timeout: 15000 });
  await expect(page.locator('label[for="in-n"]')).toBeHidden();
  await page.fill('#in-mean', '100');
  await page.fill('#in-sd', '15');
  await page.fill('#in-x', '3');
  await page.selectOption('#in-distribution', 'poisson');
  await expect(page.locator('#in-sd')).toBeHidden();
  await expect(page.locator('#in-mean')).toBeVisible();
  await page.selectOption('#in-distribution', 'f');
  await expect(page.locator('#in-mean')).toBeHidden();
  await page.fill('#in-df', '2');
  await page.fill('#in-df2', '2');
  // F(2, 2): x / (1 + x)
  await expect(page.locator(out)).toContainText('P(X ≤ 3) = 0.75 (75%)');
  await page.selectOption('#in-find', 'quantile');
  await expect(page.locator('#in-x')).toBeHidden();
  await page.fill('#in-probability', '0.75');
  await expect(page.locator(out)).toContainText('x = 3, where P(X ≤ x) = 0.75');
  await page.click('#tool-reset');
  await expect(page.locator('#in-sd')).toBeVisible();
  await expect(page.locator('#in-df')).toBeHidden();
  await expect(page.locator(out)).toHaveText('');
});

test('probability-calc: picture', async ({ page }) => {
  await page.goto(url);
  const image = page.locator('.pc-picture img');
  await expect(image).toBeHidden();
  for (const [query, blue, grey] of [
    ['distribution=binomial&x=3&n=10&p=0.5', 4, 7],
    ['distribution=binomial&find=less-than&x=3&n=10&p=0.5', 3, 8],
  ] as const) {
    await page.goto(`${url}?${query}`);
    await expect(image).toBeVisible({ timeout: 15000 });
    expect(await image.evaluate((i: HTMLImageElement) => i.decode().then(() => i.naturalWidth))).toBe(720);
    const svg = decodeURIComponent((await image.getAttribute('src')) ?? '');
    expect(svg.match(/<rect [^>]*#2a78d6/g)).toHaveLength(blue);
    expect(svg.match(/<rect [^>]*#c9c7c0/g)).toHaveLength(grey);
  }
  await page.fill('#in-x', '2.5');
  await expect(image).toBeHidden();
});

test('probability-calc: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.selectOption('#in-distribution', 'binomial');
  await page.fill('#in-x', '2.5');
  await page.fill('#in-n', '10');
  await page.fill('#in-p', '30');
  await expect(result).toContainText('write 30% or 0.3', { timeout: 15000 });
  await page.fill('#in-p', '30%');
  await expect(result).toContainText('Use 2 or 3');
  await page.fill('#in-x', '1,500');
  await expect(result).toContainText('could be 1500 or 1.500');
  await page.fill('#in-x', 'é😀');
  await expect(result).toContainText('"é😀" is not a number');
  await page.fill('#in-x', '3');
  await page.fill('#in-probability', '0.05');
  await expect(result).toContainText('not both');
  await page.fill('#in-probability', '');
  await fillLarge(page, '#in-x', '1'.repeat(200_000));
  await expect(result).toContainText('longer than 100 characters');
});

test('probability-calc: largest binomial', async ({ page }) => {
  // R 4.6.0: pbinom(500100000, 1e9, 0.5, lower = FALSE) = 1.2695541235625861e-10
  await page.goto(`${url}?distribution=binomial&find=more-than&x=500100000&n=1000000000&p=0.5`);
  await expect(page.locator(out)).toContainText('P(X > 500100000) = 1.2695541e-10', { timeout: 15000 });
  await expect(page.locator('.pc-picture img')).toBeVisible();
});
