import { test, expect, fillLarge } from './fixtures';

const url = '/tools/prime-factorization/';
const out = '#tool-output';

// Known answers. 12: OEIS A000005(12) = 6, A000203(12) = 28, A000010(12) = 4.
test('prime-factorization: exact text', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-number', '12');
  await expect(result).toContainText('Divisors (6)', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    '12 = 2² × 3\n12 = 2 × 2 × 3\n\nDivisors (6): 1, 2, 3, 4, 6, 12\nSum of divisors: 28, or 16 without 12 itself\n' +
      "Euler's totient φ(12): 4\n\nDivision by the smallest prime, step by step:\n12 ÷ 2 = 6\n6 ÷ 2 = 3\n3 ÷ 3 = 1",
  );
  // OEIS A000396: 28 is a perfect number.
  await page.fill('#in-number', '28');
  await expect(result).toContainText('Sum of divisors: 56, or 28 without 28 itself');
  // OEIS A000668: 2^31 - 1 is a Mersenne prime.
  await page.fill('#in-number', '2147483647');
  await expect(result).toContainText('2147483647 is a prime number.');
  await expect(result).toContainText('Divisors (2): 1, 2147483647');
  // Project Euler problem 3.
  await page.fill('#in-number', '600851475143');
  await expect(result).toContainText('600851475143 = 71 × 839 × 1471 × 6857');
  await expect(result).toContainText('Divisors (16)');
});

// OEIS A000005, A000203 and A000010 b-files: 360 has 24 divisors, sum 1170, totient 96.
test('prime-factorization: deep link with both parameters', async ({ page }) => {
  await page.goto(`${url}?number=360&max_divisors=5`);
  const result = page.locator(out);
  await expect(result).toContainText('360 = 2³ × 3² × 5', { timeout: 15000 });
  await expect(result).toContainText('Divisors (first 5 of 24): 1, 2, 3, 4, 5\n', { useInnerText: false });
  await expect(result).toContainText('Only the smallest 5 of 24 divisors are listed.');
  await expect(result).toContainText('Sum of divisors: 1170');
  await expect(result).toContainText("Euler's totient φ(360): 96");
});

test('prime-factorization: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?number=' }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('360 = 2³ × 3² × 5', { timeout: 15000 });
});

test('prime-factorization: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const chip = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await chip('A prime: 2147483647');
  await expect(result).toContainText('is a prime number', { timeout: 15000 });
  await chip('600851475143');
  await expect(result).toContainText('71 × 839 × 1471 × 6857');
  // GNU coreutils 9.7 factor: 2^126 - 1 = 3^3 × 7^2 × 19 × 43 × 73 × 127 × 337 × 5419 × 92737 × 649657 × 77158673929.
  await chip('38 digits: 2^126 - 1');
  await expect(result).toContainText(
    '85070591730234615865843651857942052863 = 3³ × 7² × 19 × 43 × 73 × 127 × 337 × 5419 × 92737 × 649657 × 77158673929',
  );
  await expect(result).toContainText('Divisors (first 20 of 6144)');
  await chip('360');
  await expect(result).toContainText('Divisors (24)');
});

// GNU coreutils 9.7 factor confirms both factors are prime. One of the hardest kinds of input.
test('prime-factorization: product of two 20-digit primes', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-number', '166676782438531872380713574160202896059');
  await expect(page.locator(out)).toContainText(
    '166676782438531872380713574160202896059 = 9985992696108516187 × 16691057915903028257',
    { timeout: 40000 },
  );
});

// Review: products of two 4-digit primes failed or took up to 2 minutes. GNU coreutils 9.7
// factor: 26784113 = 4519 × 5927, 1724381 = 1009 × 1709, 492714853 = 16901 × 29153,
// 6855990523 = 80953 × 84691 (both above the trial-division limit).
test('prime-factorization: products of two small primes are instant', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, expected] of [
    ['26784113', '26784113 = 4519 × 5927'],
    ['1724381', '1724381 = 1009 × 1709'],
    ['492714853', '492714853 = 16901 × 29153'],
    ['6855990523', '6855990523 = 80953 × 84691'],
  ]) {
    await page.fill('#in-number', input);
    await expect(result).toContainText(expected, { timeout: 3000 });
  }
});

// Review: the note for 0.5e1 said "read as 05"; 360.0 is read as 360 and says so.
test('prime-factorization: notes name the number that was factored', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, expected] of [
    ['0.5e1', '0.5e1 was read as 5, in scientific notation.'],
    ['012.0', 'Read as 12; the point was taken as a decimal point followed only by zeros.'],
    ['360.0', 'Read as 360; the point was taken as a decimal point followed only by zeros.'],
  ]) {
    await page.fill('#in-number', input);
    await expect(result).toContainText(expected, { timeout: 15000 });
  }
});

test('prime-factorization: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['1.500', 'could mean 1500 with a thousands separator, or 1 and a decimal part'],
    ['12,34,567', 'enter one number at a time'],
    ['12 18', 'enter one number at a time'],
    ['5-10', 'calculation or a range'],
    ['0x1F', 'Enter it in decimal digits: 31.'],
    ['1,500', '1500 = 2² × 3 × 5³'],
    ['1,500', 'the commas were taken as thousands separators'],
    ['1e6', 'in scientific notation'],
    ['-12', '-12 = -1 × 2² × 3'],
    ['-12', 'the minus sign is the separate factor -1'],
    ['1', '1 has no prime factors'],
  ]) {
    await page.fill('#in-number', input);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
});

test('prime-factorization: errors and limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['0', '0 has no prime factorization'],
    ['2.5', 'is not a whole number'],
    ['12 apples', 'without units or other text'],
    ['héllo 😀', 'without units or other text'],
    ['340282366920938463463374607431768211456', 'has 39 digits and is too large'],
  ]) {
    await page.fill('#in-number', input);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await page.fill('#in-number', '340282366920938463463374607431768211455');
  await expect(result).toContainText('3 × 5 × 17 × 257 × 641 × 65537 × 274177 × 6700417 × 67280421310721');
  await fillLarge(page, '#in-number', '9'.repeat(201));
  await expect(result).toContainText('longer than 200 characters');
  await page.fill('#in-number', '12');
  for (const max of ['0', '-1', '10001', '2.5']) {
    await page.fill('#in-max_divisors', max);
    await expect(result).toContainText('whole number from 1 to 10000');
  }
  await page.fill('#in-max_divisors', '10000');
  await page.fill('#in-number', '166969507443679424029034031829385299200');
  await expect(result).toContainText('Divisors (first 10000 of 286654464)');
  await page.fill('#in-max_divisors', '');
  await expect(result).toContainText('Divisors (first 1000 of 286654464)');
});
