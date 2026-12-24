import { test, expect } from './fixtures';

const url = '/tools/ieee754-float-inspector/';
const out = '#tool-output';

// Python: struct.pack('>f', 0.1) and '>d', decimal.Decimal for the exact values and the
// differences, float.hex() for the float64 hex float, math.nextafter for its neighbours.
test('ieee754-float-inspector: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-value', '0.1');
  await expect(result).toContainText('0x3FB999999999999A', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Read as: the number 0.1',
      '',
      'float32 (32 bits)',
      'Hex: 0x3DCCCCCD',
      'Bits: 0 01111011 10011001100110011001101',
      'Sign: 0 (positive)',
      'Exponent: 01111011 = 123, minus the bias 127 = -4',
      'Mantissa: 10011001100110011001101 = 0x4CCCCD',
      'Type: normal',
      'Formula: (-1)^0 × 2^(123 - 127) × 1.60000002384185791015625',
      'Exact value: 0.100000001490116119384765625',
      'Shortest decimal: 0.1',
      'Rounding: the stored value is 1.49e-9 above the number entered',
      'Hex float: 0x1.99999ap-4',
      'Next below and above: 0.099999994 and 0.10000001',
      'Bytes, little-endian: CD CC CC 3D',
      '',
      'float64 (64 bits)',
      'Hex: 0x3FB999999999999A',
      'Bits: 0 01111111011 1001100110011001100110011001100110011001100110011010',
      'Sign: 0 (positive)',
      'Exponent: 01111111011 = 1019, minus the bias 1023 = -4',
      'Mantissa: 1001100110011001100110011001100110011001100110011010 = 0x999999999999A',
      'Type: normal',
      'Formula: (-1)^0 × 2^(1019 - 1023) × 1.600000000000000088817841970012523233890533447265625',
      'Exact value: 0.1000000000000000055511151231257827021181583404541015625',
      'Shortest decimal: 0.1',
      'Rounding: the stored value is 5.551e-18 above the number entered',
      'Hex float: 0x1.999999999999ap-4',
      'Next below and above: 0.09999999999999999 and 0.10000000000000002',
      'Bytes, little-endian: 9A 99 99 99 99 99 B9 3F',
    ].join('\n'),
  );
});

test('ieee754-float-inspector: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ value: 'DB 0F 49 40', format: 'float32', byte_order: 'little' })}`);
  await expect(page.locator(out)).toContainText('Exact value: 3.1415927410125732421875', { timeout: 15000 });
});

test('ieee754-float-inspector: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText(/^gizza tool ieee754-float-inspector .*0\.1/);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Hex: 0x3DCCCCCD', { timeout: 15000 });
});

test('ieee754-float-inspector: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, texts] of [
    ['Bytes from memory', ['Read as: little-endian bytes, reversed to 0x40490FDB', 'Shortest decimal: 3.1415927']],
    // Wikipedia, single-precision and double-precision tables.
    ['Pi as hex', ['Read as: bits, 0x40490FDB', 'Bits: 0 10000000 10010010000111111011011']],
    ['Binary fields', ['Hex: 0xC2ED4000', 'Exact value: -118.625', 'Sign: 1 (negative)']],
    ['Smallest double', ['Type: subnormal', 'Exact value: 4.9406564584124654']],
    ['NaN', ['Hex: 0x7FC00000', 'Type: quiet NaN']],
    ['0.1', ['Hex: 0x3DCCCCCD', 'Hex: 0x3FB999999999999A']],
  ] as [string, string[]][]) {
    await page.getByRole('button', { name, exact: true }).click();
    for (const text of texts) await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('ieee754-float-inspector: every format', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [format, value, text, absent] of [
    // glibc strtof and strtod
    ['float32', '16777217.0', 'Hex: 0x4B800000', 'float64'],
    ['float64', '16777217.0', 'Hex: 0x4170000010000000', 'float32 ('],
    ['auto', '0.1f', 'as float32 because of the f', 'float64'],
    ['auto', '0x3FF0000000000001', 'Exact value: 1.0000000000000002220446049250313080847263336181640625', 'float32 ('],
    ['float32', '1e39', 'becomes infinity', 'float64'],
    ['float64', '-0', 'Hex: 0x8000000000000000', 'float32 ('],
    ['float64', '0x3DCCCCCD', 'Set format to float32 or auto', 'Hex:'],
  ]) {
    await page.selectOption('#in-format', format);
    await page.fill('#in-value', value);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toContainText(absent);
  }
});

test('ieee754-float-inspector: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [value, text] of [
    ['1,500', 'could be 1500 or 1.500'],
    ['0,1', '0,1 was read as 0.1'],
    ['40400000', 'Write 40400000.0 for the number, or 0x40400000 for the bits'],
    ['1e100000', 'could be a number or 8 hex digits'],
    ['0b101010', 'has 6 binary digits'],
    ['10f', 'write 10.0f'],
    ['DB 0F 49 40', 'set byte_order to little: that gives 3.1415927'],
    ['40091EB8 51EB851F', 'could be one float64 or two float32 values'],
    ['01000000010010010000111111011011', 'were read as bits'],
    ['1/3', 'Calculations are not supported'],
    ['0x1', 'with leading zeros'],
    ['é', 'is not a number or a bit pattern'],
    ['9'.repeat(1201), 'at most 1200 characters'],
  ]) {
    await page.fill('#in-value', value);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.selectOption('#in-byte_order', 'little');
  await page.fill('#in-value', '0.1');
  await expect(result).toContainText('byte_order little is only for bits', { timeout: 15000 });
});
