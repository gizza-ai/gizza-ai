import { test, expect, fillLarge } from './fixtures';

const url = '/tools/number-base-convert/';
const out = '#tool-output';

// 5305 = 14B9 (hex) and 123 = 1111011 = 173 = 7B: Wikipedia, "Positional notation".
test('number-base-convert: common bases and one base', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toBeEmpty();
  await page.fill('#in-number', '123');
  await expect(result).toContainText('Hexadecimal (base 16): 7B', { timeout: 15000 });
  expect((await result.textContent())?.trim()).toBe(`Binary (base 2): 1111011
Octal (base 8): 173
Decimal (base 10): 123
Hexadecimal (base 16): 7B

Number read as decimal (base 10): 123`);
  await page.fill('#in-number', '14B9');
  await expect(result).toContainText('"B" is not a digit in decimal (base 10)');
  await page.selectOption('#in-from_base', '16');
  await page.selectOption('#in-to_base', '10');
  await expect(result).toContainText('Decimal (base 10): 5305');
  await expect(result).not.toContainText('Binary');
});

// 0.0001100110011001100110011...: Python tutorial, "Floating-Point Arithmetic".
test('number-base-convert: a link with a fraction', async ({ page }) => {
  await page.goto(`${url}?number=0.1&from_base=10&to_base=2&fraction_digits=20`);
  const result = page.locator(out);
  await expect(result).toContainText('Binary (base 2): 0.0(0011)', { timeout: 15000 });
  await expect(result).toContainText('= 0.00011001100110011001...');
  await expect(result).toContainText('cut off after 20 digits, not rounded');
  await page.fill('#in-fraction_digits', '1001');
  await expect(result).toContainText('must be a whole number from 0 to 1000');
});

// Two's complement: 8-bit table on Wikipedia.
test("number-base-convert: two's complement", async ({ page }) => {
  await page.goto(`${url}?number=-126&to_base=2`);
  const result = page.locator(out);
  await expect(result).toContainText('Binary (base 2): -1111110', { timeout: 15000 });
  await page.selectOption('#in-twos_complement', 'encode');
  await expect(result).toContainText('needs the number of bits');
  await page.fill('#in-bits', '8');
  await expect(result).toContainText('Binary (base 2): 10000010');
  await page.selectOption('#in-twos_complement', 'decode');
  await page.selectOption('#in-from_base', '2');
  await page.selectOption('#in-to_base', '10');
  await page.fill('#in-number', '10000010');
  await expect(result).toContainText('Decimal (base 10): -126');
});

test('number-base-convert: groups, steps and unclear input', async ({ page }) => {
  await page.goto(`${url}?number=1234567&to_base=10`);
  const result = page.locator(out);
  await expect(result).toContainText('Decimal (base 10): 1234567', { timeout: 15000 });
  await page.check('#in-group_digits');
  await expect(result).toContainText('Decimal (base 10): 1 234 567');
  await expect(result).not.toContainText('Steps');
  await page.selectOption('#in-to_base', '16');
  await page.check('#in-steps');
  await expect(result).toContainText('Remainders from last to first: 12D687');
  for (const [number, text] of [
    ['1010', 'If it is binary'],
    ['1,500', 'can be read in two ways'],
    ['1e5', 'scientific notation or a hexadecimal number'],
    ['255\n16', 'one number at a time'],
  ]) {
    await page.fill('#in-number', number);
    await expect(result).toContainText(text);
  }
});

test('number-base-convert: examples and the length limit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['255 in the common bases', 'Octal (base 8): 377'],
    ['Binary to decimal with steps', '1×2^5 + 0×2^4 + 1×2^3 + 1×2^2 + 0×2^1 + 1×2^0 = 45'],
    ['0.1 in binary', '0.0(0011)'],
    ['-5 in 8 bits', 'Binary (base 2): 11111011'],
    ['Base 36 to decimal', 'Decimal (base 10): 1295'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  // 10,000 ones in binary are 2,500 F in hexadecimal.
  await page.selectOption('#in-from_base', '2');
  await page.selectOption('#in-to_base', '16');
  await fillLarge(page, '#in-number', '1'.repeat(10000));
  await expect(result).toContainText(`Hexadecimal (base 16): ${'F'.repeat(2500)}\n`, { timeout: 15000 });
  await fillLarge(page, '#in-number', '1'.repeat(10001));
  await expect(result).toContainText('10001 characters; the limit is 10000');
});
