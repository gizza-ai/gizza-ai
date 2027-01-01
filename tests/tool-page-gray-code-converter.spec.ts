import { test, expect, fillLarge } from './fixtures';

const url = '/tools/gray-code-converter/';
const out = '#tool-output';

// Wikipedia, "Gray code": 6 is 0110 in binary and 0101 in Gray code.
test('gray-code-converter: exact text in both directions', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-values', '0110');
  await expect(result).toContainText('Binary 0110 (decimal 6) is Gray 0101.', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Binary 0110 (decimal 6) is Gray 0101.\n\n' +
      '           Bits  Decimal  Hex\nNumber     0110  6        0x6\nGray code  0101  5        0x5\n\n' +
      'Calculation\n0110 XOR 0011 = 0101\n\n' +
      'How it was read\nInput read as ordinary numbers, in binary, because there are only the\ndigits 0 and 1. If it is already Gray code, choose Gray to binary.',
  );
  await page.fill('#in-values', '0101');
  await page.selectOption('#in-mode', 'gray_to_binary');
  await expect(result).toContainText('Gray 0101 is binary 0110 (decimal 6).');
  await expect(result).toContainText('0101 XOR 0010 XOR 0001 = 0110');
});

// SymPy's gray_to_bin gives 94C92B4A8CAB5FF6 for these 64 bits.
test('gray-code-converter: deep link with every parameter', async ({ page }) => {
  await page.goto(`${url}?values=DEADBEEFCAFEF00D&mode=gray_to_binary&base=hex&bits=64`);
  await expect(page.locator(out)).toContainText('0x94C92B4A8CAB5FF6', { timeout: 15000 });
  await expect(page.locator('#in-mode')).toHaveValue('gray_to_binary');
  await expect(page.locator('#in-base')).toHaveValue('hex');
  await expect(page.locator('#in-bits')).toHaveValue('64');
});

test('gray-code-converter: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('is Gray 0101', { timeout: 15000 });
});

// OEIS A003188: 5 -> 7, 100 -> 86, 255 -> 128. A006068: 192 -> 128, 193 -> 129, 195 -> 130.
test('gray-code-converter: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Binary 0110 to Gray', 'is Gray 0101.'],
    ['Gray 0101 to binary', 'is binary 0110 (decimal 6).'],
    ['Decimal list, 8 bits', '100      0x64  01100100  01010110   0x56         86'],
    ['Encoder readings in hex', '130      0x082  0010000010  0011000011  0x0C3        195'],
    ['4-bit Gray code table', '15       1111    1000       0x8          8'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('gray-code-converter: each base, and digits with two readings', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-values', '101');
  await expect(result).toContainText('101 was read as binary digits', { timeout: 15000 });
  await expect(result).toContainText('Binary 101 (decimal 5) is Gray 111.');
  await page.selectOption('#in-base', 'decimal');
  await expect(result).toContainText('Binary 1100101 (decimal 101) is Gray 1010111.');
  await page.selectOption('#in-base', 'hex');
  await expect(result).toContainText('Binary 000100000001 (hex 0x101, decimal 257) is Gray 000110000001.');
  await page.selectOption('#in-base', 'binary');
  await expect(result).not.toContainText('Notes');
  await page.selectOption('#in-base', 'auto');
  for (const [values, text] of [
    ['1,500', 'thousands separators or 2 separate values'],
    ['1011 0110', 'underscores: 1011_0110'],
    ['0110b', 'can be binary 0110 or hex'],
    ['-5', 'is negative'],
    ['18446744073709551616', 'more than 64 bits'],
    ['六', 'which is not a digit'],
  ]) {
    await page.fill('#in-values', values);
    await expect(result).toContainText(text);
  }
});

test('gray-code-converter: width, sequence and limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-values', '6');
  await page.fill('#in-bits', '8');
  await expect(result).toContainText('Binary 00000110 (decimal 6) is Gray 00000101.', { timeout: 15000 });
  await page.fill('#in-bits', '2');
  await expect(result).toContainText('6 needs 3 bits, but bits is 2');
  await page.selectOption('#in-mode', 'sequence');
  await expect(result).toContainText('has 4 codes, for the numbers 0 to 3');
  await expect(result).toContainText('The values were not used');
  await page.fill('#in-bits', '12');
  await expect(result).toContainText('4095     111111111111  100000000000  0x800        2048');
  await page.fill('#in-bits', '13');
  await expect(result).toContainText('whole number from 1 to 12');
  await page.fill('#in-bits', '');
  await page.selectOption('#in-mode', 'binary_to_gray');
  await fillLarge(page, '#in-values', '7\n'.repeat(500));
  await expect(result).toContainText('500 values converted from binary to Gray code.');
  await fillLarge(page, '#in-values', '7\n'.repeat(501));
  await expect(result).toContainText('more than 500 values');
});
