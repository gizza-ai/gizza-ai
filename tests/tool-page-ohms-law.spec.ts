import { test, expect } from './fixtures';

const url = '/tools/ohms-law/';
const out = '#tool-output';

// Printed on https://www.pearson.com/channels/calculators/ohms-law-calculator, example 1:
// 12 V and 24 Ω give 0.5 A and 6 W.
test('ohms-law: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-voltage', '12 V');
  await expect(result).toHaveText('');
  await page.fill('#in-resistance', '24');
  await expect(result).toContainText('500 mA', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Current: 500 mA',
      'Power: 6 W',
      '',
      'Given:',
      'Voltage: 12 V',
      'Resistance: 24 Ω',
      '',
      'Calculation:',
      '- I = V ÷ R = 12 V ÷ 24 Ω = 500 mA',
      '- P = V² ÷ R = (12 V)² ÷ 24 Ω = 6 W',
    ].join('\n'),
  );
});

// OpenStax, College Physics 2e, example 20.7: 411 W in 0.350 Ω is 34.3 A. With Python's decimal
// module, √(411 ÷ 0.35) = 34.267853.
test('ohms-law: deep link', async ({ page }) => {
  const query = new URLSearchParams({ voltage: 'solve', current: 'solve', resistance: '0.350 Ω', power: '411 W' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Current: 34.2679 A', { timeout: 15000 });
});

test('ohms-law: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool ohms-law \"12 V\" 'current=solve' 'resistance=330' 'power=solve'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  // By hand: 12 / 330 = 0.0363636 and 144 / 330 = 0.436364
  await expect(page.locator(out)).toContainText('Current: 36.3636 mA\nPower: 436.364 mW', { timeout: 15000 });
});

test('ohms-law: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, texts] of [
    // By hand: 5 / 330, 25 / 330
    ['5 V across 330 Ω', ['Current: 15.1515 mA', 'Power: 75.7576 mW']],
    ['Resistance from 12 V and 200 mA', ['Resistance: 60 Ω', 'Power: 2.4 W']],
    // OpenStax, Physics, 19.4: 0.50 A
    ['60 W bulb at 120 V', ['Current: 500 mA', 'Resistance: 240 Ω']],
    // √250
    ['Highest voltage for a 1k, 1/4 W resistor', ['Voltage: 15.8114 V', 'Current: 15.8114 mA']],
    ['75 mV shunt at 50 A', ['Resistance: 1.5 mΩ', 'Power: 3.75 W']],
  ] as [string, string[]][]) {
    await page.getByRole('button', { name, exact: true }).click();
    for (const text of texts) await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('ohms-law: impossible and superfluous values', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-voltage', '12');
  for (const [field, value, text] of [
    ['resistance', '0', 'short circuit'],
    ['resistance', '-4', 'never below 0'],
    ['current', '0', 'open circuit'],
    ['current', '-2', 'opposite signs'],
    ['power', '-5', 'only takes up power'],
    ['power', '36', 'Resistance: 4 Ω'],
  ]) {
    await page.fill(`#in-${field}`, value);
    await expect(result).toContainText(text, { timeout: 15000 });
    await page.fill(`#in-${field}`, '');
  }
  await page.fill('#in-current', '3');
  await page.fill('#in-resistance', '4');
  await expect(result).toContainText('3 values are given (voltage, current, resistance)');
});

test('ohms-law: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [field, other, cases] of [
    ['voltage', 'resistance', [
      ['1,500', 'could be 1500 or 1.500'],
      ['12,5', '12,5 was read as 12.5'],
      ['500 MV', 'For millivolts write 500 mV'],
      ['230 VAC', 'was read as an RMS value'],
      ['10 Vpp', 'peak values give a wrong power'],
      ['3V3', 'Voltage: 3.3 V'],
      ['2 A', 'Put it in current'],
      ['é', 'is not a value'],
      ['9'.repeat(101), 'at most 100 characters'],
    ]],
    ['current', 'voltage', [
      ['20', 'For milliamps write 20 mA'],
      ['20 MA', 'with a capital M'],
      ['20m', 'Write 20 mA'],
    ]],
    ['resistance', 'voltage', [
      ['10m', 'could be milliohms or megohms'],
      ['10 mΩ', 'was read as milliohms'],
      ['4E7', 'in an older notation, 4.7 Ω'],
      ['4k7', 'Resistance: 4.7 kΩ'],
      ['1 500', 'without spaces'],
    ]],
    ['power', 'voltage', [
      ['5 MW', 'was read as megawatts'],
      ['1 hp', '735.5 W (metric)'],
      ['1/4 W', 'Power: 250 mW'],
    ]],
  ] as [string, string, string[][]][]) {
    await page.fill(`#in-${other}`, '1');
    for (const [value, text] of cases) {
      await page.fill(`#in-${field}`, value);
      await expect(result).toContainText(text, { timeout: 15000 });
    }
    await page.fill(`#in-${field}`, '');
    await page.fill(`#in-${other}`, '');
  }
});

// In capitals, mV would read MV, which the tool refuses.
test('ohms-law: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  for (const name of ['voltage', 'current', 'resistance', 'power']) {
    await expect(page.locator(`label[for="in-${name}"]`)).toHaveCSS('text-transform', 'none');
  }
});
