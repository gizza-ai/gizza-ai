import { test, expect } from './fixtures';

const url = '/tools/decibel-calc/';
const out = '#tool-output';

// 30 dBm is 1 W: https://www.rapidtables.com/convert/power/dBm_to_Watt.html
test('decibel-calc: exact result for a level', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-expression', '30 dBm in W');
  await expect(result).toContainText('30 dBm = 1 W', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      '30 dBm = 1 W',
      'Kind: power quantity, 10 × log10',
      'Formula: P = 1 mW × 10^(30 / 10) = 1 W',
      'Same value: 0 dBW',
      '',
      'For volts, add the impedance, such as "at 50 ohm".',
    ].join('\n'),
  );
  // 1 V is 0 dBV and 2.2185 dBu, because 0 dBu is √0.6 V.
  await page.fill('#in-expression', '1 V');
  await expect(result).toContainText('1 V = 0 dBV');
  await expect(result).toContainText('2.2185 dBu');
});

// √(1 mW × 50 Ω) = 0.223607 V
test('decibel-calc: deep link with an impedance', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ expression: '0 dBm in V', impedance: '50' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('0 dBm = 0.223607 V', { timeout: 15000 });
  await page.fill('#in-impedance', '600');
  await expect(result).toContainText('0 dBm = 0.774597 V');
  await page.fill('#in-impedance', '');
  await expect(result).toContainText('needs the impedance');
});

test('decibel-calc: both readings, or the chosen one', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-expression', 'ratio 2');
  await expect(result).toContainText('3.0103 dB as a power ratio', { timeout: 15000 });
  await expect(result).toContainText('6.0206 dB as a voltage, current or pressure ratio');
  await page.selectOption('#in-kind', 'field');
  await expect(result).not.toContainText('3.0103 dB');
  await page.selectOption('#in-kind', 'auto');
  await page.fill('#in-expression', '80 dB + 85 dB');
  await expect(result).toContainText('86.1933 dB as levels of separate sources');
  await expect(result).toContainText('165 dB as gains in a chain');
  await page.selectOption('#in-combine', 'levels');
  await expect(result).not.toContainText('165 dB');
});

test('decibel-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [name, text] of [
    ['0 dBm in V at 50 ohm', '0 dBm = 0.223607 V'],
    ['80 dB + 85 dB', '80 dB + 85 dB = 86.1933 dB'],
    ['Ratio 2 in dB', 'ratio 2 = 6.0206 dB'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await expect(result).not.toContainText('impedance was not used');
});

test('decibel-calc: errors say what to write', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, text] of [
    ['5', '5 has no unit'],
    ['0 W in dBm', 'no decibel value'],
    ['100 mw in dBm', 'mW (milli) or MW (mega)'],
    ['-12 dBFS in V', 'full scale of a digital system'],
  ]) {
    await page.fill('#in-expression', input);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});
