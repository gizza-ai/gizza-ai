import { test, expect } from './fixtures';

const url = '/tools/sequence-generate/';
const out = '#tool-output';

// Known answers: OEIS A000045, A000040, A000217.
test('sequence-generate: exact text', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toContainText('20 terms, F(0) to F(19) = 4181', { timeout: 15000 });
  await page.fill('#in-count', '5');
  await expect(result).toContainText('5 terms');
  expect(await result.textContent()).toBe(
    '0, 1, 1, 2, 3\n\n5 terms, F(0) to F(4) = 3\nSum: 7\n' +
      'Formula: F(n) = F(n-1) + F(n-2), with F(0) = 0 and F(1) = 1 (OEIS A000045)\n' +
      'Note: Starts at F(0) = 0. For 1, 1, 2, 3 set "Start at term number" to 1.',
  );
  await page.fill('#in-start_index', '1');
  await expect(result).toContainText('1, 1, 2, 3, 5');
  await expect(result).not.toContainText('Note:');
});

// OEIS A007504(25) = 1060 is the sum of the 25 primes up to 100.
test('sequence-generate: deep link', async ({ page }) => {
  await page.goto(`${url}?type=primes&up_to=100&separator=newline`);
  const result = page.locator(out);
  await expect(result).toContainText('25 terms, p(1) to p(25) = 97', { timeout: 15000 });
  await expect(result).toContainText('Sum: 1060');
  expect(await result.textContent()).toMatch(/^2\n3\n5\n7\n11\n/);
});

test('sequence-generate: only the fields of the sequence are shown', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-first_term')).toBeHidden();
  await page.selectOption('#in-type', 'arithmetic');
  await expect(result).toHaveText('Fill in the first term and the common difference, such as 3 and 5.');
  await expect(page.locator('#in-ratio')).toBeHidden();
  await page.fill('#in-first_term', '10');
  await page.fill('#in-difference', '-3');
  await page.fill('#in-up_to', '0');
  await expect(result).toContainText('10, 7, 4, 1');
  await expect(result).toContainText('so "Stop at this value" is the smallest value that can be listed');
  // Values of the old sequence do not get in the way of the new one.
  await page.selectOption('#in-type', 'triangular');
  await page.fill('#in-up_to', '21');
  await expect(result).toContainText('1, 3, 6, 10, 15, 21');
  await expect(page.locator('#in-first_term')).toBeHidden();
  // From a link they are left out, and named.
  await page.goto(`${url}?type=primes&first_term=5&count=3`);
  await expect(result).toContainText('2, 3, 5', { timeout: 15000 });
  await expect(page.locator('#seq-dropped')).toHaveText('Left out because this sequence does not use it: first term.');
  await expect(page.locator('#in-first_term')).toBeHidden();
  await page.selectOption('#in-type', 'squares');
  await expect(page.locator('#seq-dropped')).toBeHidden();
});

// OEIS A000045.
test('sequence-generate: the examples printed on the page work', async ({ page }) => {
  await page.goto(url);
  const codes = page.locator('.tool-cli-code');
  await expect(codes.first()).toHaveText('gizza tool sequence-generate "fibonacci"');
  const link = (await codes.filter({ hasText: '?type=' }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89\n', { timeout: 15000, useInnerText: false });
});

test('sequence-generate: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const chip = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await chip('Start at 3, add 5');
  await expect(result).toContainText('3, 8, 13, 18, 23, 28, 33, 38, 43, 48', { timeout: 15000 });
  // OEIS A000079.
  await chip('Powers of 2');
  await expect(result).toContainText('1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768');
  await expect(page.locator('#in-difference')).toBeHidden();
  await chip('100th prime');
  await expect(result).toContainText('1 term: p(100) = 541');
  await chip('Primes up to 100');
  await expect(result).toContainText('25 terms');
  await chip('First 20 Fibonacci numbers');
  await expect(result).toContainText('F(19) = 4181');
});

// Two readings: refused, or named in the result.
test('sequence-generate: ambiguous input', async ({ page }) => {
  await page.goto(`${url}?type=geometric&first_term=1,500&ratio=1/2&count=3`);
  const result = page.locator(out);
  await expect(result).toContainText('1500, 750, 375', { timeout: 15000 });
  await expect(result).toContainText('1,500 was read as 1500');
  await page.fill('#in-ratio', '50%');
  await expect(result).toContainText('Growth of 50% per term is the ratio 1.5');
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-ratio', '1/3');
  await page.fill('#in-first_term', '1');
  await expect(result).toContainText('1, 1/3, 1/9');
});

test('sequence-generate: limits', async ({ page }) => {
  await page.goto(`${url}?type=squares&count=10000`);
  const result = page.locator(out);
  await expect(result).toContainText('10000 terms, 1^2 to 10000^2 = 100000000', { timeout: 15000 });
  await page.fill('#in-count', '10001');
  await expect(result).toContainText('"How many terms" must be a whole number from 1 to 10000');
  await page.selectOption('#in-type', 'fibonacci');
  await page.fill('#in-count', '10000');
  await expect(result).toContainText('longer than 200000 characters');
  await expect(result).toContainText('set "How many terms" to 1373 or less');
});

// OEIS A000032: L(0) = 2, L(1) = 1, L(2) = 3, so 1 is the only Lucas number that is not above 1.
test('sequence-generate: Lucas numbers up to 1', async ({ page }) => {
  await page.goto(`${url}?type=lucas&up_to=1`);
  const result = page.locator(out);
  await expect(result).toContainText('1 term: L(1) = 1', { timeout: 15000 });
  await expect(result).toContainText('Note: L(0) = 2 is above "Stop at this value" = 1, so the list starts at L(1).');
  await page.fill('#in-up_to', '0');
  await expect(result).toContainText('L(1) = 1 is already above "Stop at this value" = 0. No later term is smaller.');
});

// Scientific notation: 1.5e3 = 1500. 3248! has 9998 digits and 3249! has 10001 (CPython).
test('sequence-generate: corrections and notes', async ({ page }) => {
  await page.goto(`${url}?type=arithmetic&first_term=-1,5e3&difference=1&count=2`);
  const result = page.locator(out);
  await expect(result).toContainText('with a point for decimals: -1.5e3', { timeout: 15000 });
  await page.fill('#in-first_term', '-1.5e3');
  await expect(result).toContainText('-1500, -1499');
  await page.fill('#in-first_term', '3.125');
  await expect(result).toContainText('3.125, 4.125');
  await expect(result).not.toContainText('Note:');
  await page.goto(`${url}?type=factorials&start_index=3248&count=10`);
  await expect(result).toContainText('Only 1 term, 3248!, fits: set "How many terms" to 1.', { timeout: 15000 });
});

// CPython trial division: the 18295th prime is 203897, the 19999th 224729, and the sum of the 10000th to 19999th
// is 1641469906. The page runs 32-bit wasm, where the square of a prime above 65535 does not fit.
test('sequence-generate: primes at the largest start and count', async ({ page }) => {
  await page.goto(`${url}?type=primes&start_index=10000&count=10000`);
  const result = page.locator(out);
  await expect(result).toContainText('10000 terms, p(10000) to p(19999) = 224729', { timeout: 15000 });
  await expect(result).toContainText('Sum: 1641469906');
  await expect(result).toContainText('203873, 203897, 203909, 203911');
});

// Subtraction: 5, 4, 3. From 1 to 2 in steps of 1e-100 is 1e100 terms;
// CPython decimal: the first 1926 of them take up at most 200000 characters.
test('sequence-generate: messages about the value to stop at', async ({ page }) => {
  await page.goto(`${url}?type=arithmetic&first_term=5&difference=-1&up_to=3&count=2`);
  const result = page.locator(out);
  await expect(result).toContainText('the next one is 3.', { timeout: 15000 });
  await expect(result).not.toContainText('smallest value');
  await page.fill('#in-count', '');
  await expect(result).toContainText('5, 4, 3');
  await expect(result).toContainText('smallest value that can be listed');
  await page.fill('#in-first_term', '1');
  await page.fill('#in-difference', '1e-100');
  await page.fill('#in-up_to', '2');
  await expect(result).toContainText('There are more than 10000 terms before "Stop at this value" is passed.');
  await expect(result).toContainText('Use a "Stop at this value" closer to the first term, or set "How many terms" to 1926 or less.');
});
