import { test, expect, fillLarge } from './fixtures';

const url = '/tools/roman-numeral-converter/';
const out = '#tool-output';
const line = '\u0305';

// Wikipedia, "Roman numerals": 2026 = MMXXVI, 1776 = MDCCLXXVI, 3999 = MMMCMXCIX.
test('roman-numeral-converter: both directions, exact text', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-input', '2026');
  await expect(result).toContainText('MMXXVI', { timeout: 15000 });
  expect(await result.textContent()).toBe('MMXXVI\n\n2026 = MM (2000) + XX (20) + VI (6)');
  await page.fill('#in-input', 'mdcclxxvi');
  await expect(result).toContainText('1776');
  expect(await result.textContent()).toBe('1776\n\nMDCCLXXVI = M (1000) + DCC (700) + LXX (70) + VI (6)');
});

test('roman-numeral-converter: deep link with every option', async ({ page }) => {
  await page.goto(`${url}?input=3999%0A4000&large_numbers=underscore&letter_case=lower`);
  await expect(page.locator(out)).toContainText('3999 = mmmcmxcix', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe('3999 = mmmcmxcix\n4000 = _i_v');
});

test('roman-numeral-converter: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?input=' }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('MMXXVI', { timeout: 15000 });
});

test('roman-numeral-converter: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const chip = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await chip('25000');
  await expect(result).toContainText(`X${line}X${line}V${line}`, { timeout: 15000 });
  await chip('Date: 22, 12, 2026');
  await expect(result).toContainText('2026 = MMXXVI');
  expect(await result.textContent()).toBe('22 = XXII\n12 = XII\n2026 = MMXXVI');
  await chip('Clock face: IIII');
  await expect(result).toContainText('The standard form of 4 is IV.');
  await chip('MCMXCIV');
  await expect(result).toContainText('CM (900)');
  expect(await result.textContent()).toMatch(/^1994\n/);
  await chip('2026');
  await expect(result).toContainText('MMXXVI');
});

test('roman-numeral-converter: notation and case', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  // CalculatorSoup: _C_M is 900,000.
  await page.fill('#in-input', '_C_M');
  await expect(result).toContainText('900000', { timeout: 15000 });
  await page.fill('#in-input', '900000');
  await expect(result).toContainText(`C${line}M${line}`);
  await page.selectOption('#in-large_numbers', 'underscore');
  await expect(result).toContainText('_C_M');
  await page.selectOption('#in-letter_case', 'lower');
  await expect(result).toContainText('_c_m');
});

test('roman-numeral-converter: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['0', 'There is no Roman numeral for 0'],
    ['-5', 'is negative'],
    ['4000000', 'The largest number that can be converted is 3999999'],
    ['1,994', 'Write 1994 for one number'],
    ['1 994', 'has a space in it'],
    ['3.5', 'is not a whole number'],
    ['22/12/2026', 'looks like a date'],
    ['IC', 'If IC is meant to be 99, write XCIX'],
    ['VV', 'V cannot be repeated'],
    ['(IV)', '_I_V is 4000'],
    ['4, hello', 'Value 2: "hello" is not a Roman numeral'],
    ['X😀', 'contains "😀"'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
});

test('roman-numeral-converter: size limit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-input', '8\n'.repeat(5000));
  await expect(result).toContainText('8 = VIII', { timeout: 15000 });
  expect((await result.textContent())?.split('\n').length).toBe(5000);
  await fillLarge(page, '#in-input', '8\n'.repeat(5000) + '8');
  await expect(result).toContainText('longer than 10000 characters');
});
