import { test, expect } from './fixtures';

const url = '/tools/voltage-divider-calc/';
const out = '#tool-output';

// Printed on https://www.pearson.com/channels/calculators/voltage-divider-calculator:
// 5 V over 10 kΩ and 20 kΩ is 3.33 V, 0.167 mA and 0.83 mW.
test('voltage-divider-calc: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-vin', '5 V');
  await page.fill('#in-r1', '10k');
  await expect(result).toHaveText('');
  await page.fill('#in-r2', '20k');
  await expect(result).toContainText('3.33333 V', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Output voltage (Vout, across R2): 3.33333 V',
      '',
      'Input voltage (Vin): 5 V',
      'R1 (top, from input to output): 10 kΩ',
      'R2 (bottom, from output to ground): 20 kΩ',
      '',
      'Current: 166.667 µA',
      'Power: R1 277.778 µW, R2 555.556 µW, total 833.333 µW',
      'Output resistance (R1 ∥ R2): 6.66667 kΩ',
      '',
      'Calculation: Vout = Vin × R2 ÷ (R1 + R2) = 5 V × 20 kΩ ÷ (10 kΩ + 20 kΩ) = 3.33333 V',
    ].join('\n'),
  );
});

// Texas Instruments, TPS629210-Q1 datasheet, table 9-2: 619 kΩ and 137 kΩ keep 0.6 V at 3.311 V.
test('voltage-divider-calc: deep link', async ({ page }) => {
  const query = new URLSearchParams({ vin: 'solve', r1: '619 kΩ', r2: '137k', vout: '600 mV' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Input voltage (Vin): 3.31095 V', { timeout: 15000 });
});

test('voltage-divider-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool voltage-divider-calc \"12 V\" 'r1=10k' 'r2=solve' 'vout=3.3 V'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('ground): 3.7931 kΩ', { timeout: 15000 });
});

test('voltage-divider-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Output of 5 V over 10k and 20k', 'across R2): 3.33333 V'],
    // By hand: 12 × 3.9 / 13.9 = 3.36691
    ['R2 for 12 V to 3.3 V', 'E24 (±5%): 3.9 kΩ gives Vout = 3.36691 V (+2.03%)'],
    // The next two are printed on the Pearson page: 8 kΩ, and 1.667 V.
    ['R1 for 9 V to 5 V', 'R1 (top, from input to output): 8 kΩ'],
    ['With a load of 1k', 'with the load): 1.66667 V'],
    // By hand: 2.98 × 133 / 33 = 12.0103
    ['Battery voltage from an ADC reading', 'Input voltage (Vin): 12.0103 V'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('voltage-divider-calc: missing values and impossible voltages', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-vin', '5');
  await page.fill('#in-vout', '3.3');
  await expect(result).toContainText('r2 = 10k needs r1 = 5.15152 kΩ', { timeout: 15000 });
  await page.fill('#in-r1', '1k');
  await page.fill('#in-r2', '1k');
  await expect(result).toContainText('nothing to calculate');
  await page.fill('#in-r2', '');
  await page.fill('#in-load', '1k');
  await expect(result).toContainText('No r2 can give 3.3 V with this load');
  await page.fill('#in-load', '');
  await page.fill('#in-vout', '12');
  await expect(result).toContainText('vout (12 V) is larger than vin (5 V)');
  await page.fill('#in-vout', '-3');
  await expect(result).toContainText('opposite signs');
  await page.fill('#in-vin', '-5');
  // 1k × 3 / 2
  await expect(result).toContainText('ground): 1.5 kΩ');
});

test('voltage-divider-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-vin', '5 V');
  await page.fill('#in-r2', '1k');
  for (const [r1, text] of [
    ['4,700', 'could be 4700 or 4.700'],
    ['4,7k', '4,7 was read as 4.7'],
    ['10m', 'write 10M, for milliohms write 10 milliohm'],
    ['4E7', 'in an older notation, 4.7 Ω'],
    ['10', 'was read as 10 Ω. For kilohms write 10k'],
    ['1 500', 'without spaces'],
    ['10k 5%', 'Tolerances are not used here'],
    ['4k7', 'input to output): 4.7 kΩ'],
    ['5 V', 'is a voltage'],
    ['-1k', 'always above 0'],
    ['0', 'same as vin'],
    ['é', 'is not a value'],
    ['9'.repeat(101), 'at most 100 characters'],
  ]) {
    await page.fill('#in-r1', r1);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-r1', '1k');
  for (const [vin, text] of [
    ['3V3', 'across R2): 1.65 V'],
    ['500 MV', 'For millivolts write 500 mV'],
    ['12 VAC', 'is an AC voltage'],
    ['1,500', 'could be 1500 or 1.500'],
  ]) {
    await page.fill('#in-vin', vin);
    await expect(result).toContainText(text);
  }
  await page.fill('#in-vin', '5');
  await page.fill('#in-load', '10 mA');
  await expect(result).toContainText('3.3 V ÷ 10 mA is 330 Ω');
});

// In capitals, mV would read MV, which the tool refuses.
test('voltage-divider-calc: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  for (const name of ['vin', 'r1', 'r2', 'vout', 'load']) {
    await expect(page.locator(`label[for="in-${name}"]`)).toHaveCSS('text-transform', 'none');
  }
});
