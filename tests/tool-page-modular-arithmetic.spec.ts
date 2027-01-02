import { test, expect, fillLarge } from './fixtures';

const url = '/tools/modular-arithmetic/';
const out = '#tool-output';

test('modular-arithmetic: GCD and LCM without choosing an operation', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-numbers', '48, 36');
  await expect(page.locator(out)).toContainText('GCD: 12', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'GCD: 12',
      'LCM: 144',
      '',
      'Read as: 48, 36',
      '',
      'Steps',
      '  1. 48 = 1 × 36 + 12',
      '  2. 36 = 3 × 12 + 0',
      '  3. The last divisor, 12, leaves no remainder, so it is the GCD',
      '  4. LCM = 48 × 36 ÷ 12 = 144',
    ].join('\n'),
  );
});

// Python 3.13: pow(7, 128, 13) = 3, pow(3, -1, 11) = 4, pow(4, 13, 497) = 445, -7 % 3 = 2.
test('modular-arithmetic: every operation', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [operation, numbers, exponent, modulus, text] of [
    ['power', '4', '13', '497', 'Result: 445'],
    ['power', '3', '-2', '11', 'Result: 5'],
    ['inverse', '3', '', '11', 'Check: 3 × 4 = 12 = 11 × 1 + 1'],
    ['inverse', '3', '', '6', 'No result: 3 has no inverse modulo 6, because gcd(3, 6) = 3, not 1'],
    ['mod', '-7', '', '3', 'Result: 2'],
    ['extended_gcd', '240, 46', '', '', 'Check: 240 × (-9) + 46 × 47 = 2'],
    ['gcd_lcm', '0, 0', '', '', 'by convention gcd(0, 0) = 0'],
  ]) {
    await page.selectOption('#in-operation', operation);
    await page.fill('#in-numbers', numbers);
    await page.fill('#in-exponent', exponent);
    await page.fill('#in-modulus', modulus);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('modular-arithmetic: deep link', async ({ page }) => {
  const query = new URLSearchParams({ operation: 'power', numbers: '7', exponent: '128', modulus: '13' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Result: 3', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Read as: 7^128 mod 13');
});

test('modular-arithmetic: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText(`gizza tool modular-arithmetic "gcd_lcm" 'numbers=48, 36'`);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('GCD: 12', { timeout: 15000 });
});

test('modular-arithmetic: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['GCD and LCM of 48, 36, 120', 'LCM: 720'],
    ['7^128 mod 13', 'Result: 3'],
    ['Inverse of 3 mod 11', 'Result: 4'],
    ['Bézout for 240 and 46', 'All pairs: x = -9 + 23k, y = 47 - 120k'],
    ['-7 mod 3', 'JavaScript, Go and Rust gives -1'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('modular-arithmetic: unclear input is refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [numbers, text] of [
    ['48,180', '“48,180” was read as 48 and 180'],
    ['1,500, 2,000', 'could separate two numbers or be part of one'],
    ['1.500, 7', 'could be 1500 or the decimal number 1.500'],
    ['48 -36', 'read as a negative number'],
    ['48,,36', 'empty place'],
    ['1500', 'only one'],
    ['é😀, 5', 'not a whole number'],
  ]) {
    await page.fill('#in-numbers', numbers);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await fillLarge(page, '#in-numbers', '1 '.repeat(1001));
  await expect(result).toContainText('there are 1001 numbers, and the limit is 1000');
  await page.selectOption('#in-operation', 'mod');
  await page.fill('#in-numbers', '7');
  await page.fill('#in-modulus', '0');
  await expect(result).toContainText('division by 0');
  await page.fill('#in-modulus', '5');
  await page.fill('#in-exponent', '2');
  await expect(result).toContainText('choose power');
});

// Fermat's little theorem: 3^(p-1) mod p = 1 for the Mersenne prime p = 2^3217 - 1 (969 digits).
test('modular-arithmetic: a power of 969 digits', async ({ page }) => {
  await page.goto(url);
  await page.selectOption('#in-operation', 'power');
  await page.fill('#in-numbers', '3');
  await page.fill('#in-exponent', '2^3217-2');
  await page.fill('#in-modulus', '2^3217-1');
  await expect(page.locator(out)).toContainText('Result: 1\n', { timeout: 30000, useInnerText: true });
});

test('modular-arithmetic: nothing is wider than a phone', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 800 });
  await page.goto(url);
  await page.selectOption('#in-operation', 'mod');
  await page.fill('#in-numbers', '9'.repeat(500));
  await page.fill('#in-modulus', '10^400');
  await expect(page.locator(out)).toContainText('Result: 9999', { timeout: 15000 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
  await page.setViewportSize({ width: 1280, height: 720 });
});
