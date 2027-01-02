import { test, expect, fillLarge } from './fixtures';

const url = '/tools/ratio-calc/';
const out = '#tool-output';

test('ratio-calc: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-ratio', '1920:1080');
  await expect(page.locator(out)).toContainText('Lowest terms: 16:9', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Lowest terms: 16:9',
      'As 1:n: 1:0.5625',
      'As n:1: 16/9:1 ≈ 1.77777777778:1',
      'Read as: 1920 : 1080',
      '',
      'Part of the total',
      '  1920: 64%',
      '  1080: 36%',
      '',
      'Steps',
      '  1. Divide each term by 120: 1920:1080 becomes 16:9',
    ].join('\n'),
  );
});

// OpenStax Prealgebra 2e, examples 6.42 to 6.44: 36, 64 and -7. Example 5.60: 10/19.
test('ratio-calc: proportions with the unknown in any place', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [ratio, text] of [
    ['x/63 = 4/7', 'x = 36'],
    ['144/a = 9/4', 'a = 64'],
    ['52/91 = -4/y', 'y = -7'],
    ['1 1/4 to 2 3/8', 'Lowest terms: 10:19'],
    ['4/9 = 12/28', 'The ratios are not equal'],
    ['1:2:3 = x:8:y', 'Solved: 1:2:3 = 4:8:12'],
  ]) {
    await page.fill('#in-ratio', ratio);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('ratio-calc: deep link', async ({ page }) => {
  const query = new URLSearchParams({ ratio: '1:1:1', split: '$100' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Split of 100\n  1: 33.34 (exact: 100/3)\n  1: 33.33 (exact: 100/3)\n  1: 33.33 (exact: 100/3)', {
    timeout: 15000,
    useInnerText: true,
  });
});

test('ratio-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool ratio-calc "2:3"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Split of 120', { timeout: 15000 });
});

test('ratio-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Simplify 1920:1080', 'Lowest terms: 16:9'],
    ['Solve 3:4 = 9:x', 'x = 12'],
    ['Split 120 in 2:3', '  3: 72'],
    ['Split $100 three ways', '33.34'],
    ['Scale a 1:2:3 mix', 'Scaled ratio: 3.5:7:10.5'],
    ['Ratio of fractions', 'Lowest terms: 3:2'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('ratio-calc: unclear input is refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [ratio, text] of [
    ['1,500:2', 'could be 1500 or the decimal 1.500'],
    ['3/4', 'If you mean 3 out of 4 equal parts, the ratio of the parts is 3:1'],
    ['16x9', '“16x9” is 16 to 9'],
    ['1 in 4', '1:3 as parts and 1:4 as part to whole'],
    ['1/2/3', 'more than one “/”'],
    ['3-4', 'no ratio sign'],
    ['x:4 = 9:x', 'in two places'],
    ['0:0', 'All terms are 0'],
    ['-4:6', 'different signs'],
    ['é😀', 'not supported'],
  ]) {
    await page.fill('#in-ratio', ratio);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await fillLarge(page, '#in-ratio', '1:'.repeat(1001));
  await expect(result).toContainText('longer than 2000 characters');
});

test('ratio-calc: split and scale fields', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-scale_term')).toHaveValue('1');
  await page.fill('#in-ratio', '3:5');
  await page.fill('#in-scale_to', '45');
  await page.fill('#in-scale_term', '2');
  await expect(result).toContainText('Scaled ratio: 27:45', { timeout: 15000 });
  await expect(result).toContainText('Total: 72');
  await page.fill('#in-scale_term', '3');
  await expect(result).toContainText('from 1 to 2');
  await page.fill('#in-scale_term', '');
  await page.fill('#in-scale_to', '');
  await page.fill('#in-split', '10.01');
  await expect(result).toContainText('Split of 10.01\n  3: 3.75375\n  5: 6.25625', { useInnerText: true });
  await page.fill('#in-decimals', '2');
  await expect(result).toContainText('5: 6.26');
  await page.fill('#in-decimals', '1');
  await expect(result).toContainText('not a whole number of units of 0.1');
  await page.fill('#in-decimals', '11');
  await expect(result).toContainText('from 0 to 10');
});

test('ratio-calc: nothing is wider than a phone', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 800 });
  await page.goto(url);
  await page.fill('#in-ratio', `${'9'.repeat(40)}:7`);
  await expect(page.locator(out)).toContainText('Lowest terms: 9999', { timeout: 15000 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
  await page.setViewportSize({ width: 1280, height: 720 });
});
