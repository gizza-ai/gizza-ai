import { test, expect } from './fixtures';

const url = '/tools/led-resistor-calc/';
const out = '#tool-output';

// https://www.firgelliauto.com/blogs/engineering-calculators/led-calculator: 9 V, 2 V and 20 mA
// need 350 Ω, the next E12 value is 390 Ω with 17.95 mA; the LED takes 22.2% of the power.
test('led-resistor-calc: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-supply', '9 V');
  await page.fill('#in-forward_voltage', '2 V');
  await expect(result).toHaveText('');
  await page.selectOption('#in-e_series', 'E12');
  await page.fill('#in-current', '20 mA');
  await expect(result).toContainText('Resistor: 350 Ω', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Resistor: 350 Ω',
      'Nearest E12 value (±10%): 330 Ω gives 21.2121 mA (+6.06%), more than you want',
      'Next higher E12 value: 390 Ω gives 17.9487 mA (-10.26%), the safer choice',
      '',
      'Supply: 9 V',
      'LEDs: 1 LED, 2 V',
      'Current: 20 mA',
      'Voltage across the resistor: 7 V',
      '',
      'Power in the resistor: 140 mW (use a resistor rated 1/2 W or more)',
      'Power in the LED: 40 mW',
      'Total power: 180 mW, 22.2% of it in the LED',
      '',
      'Calculation: R = (supply − forward voltage) ÷ current = (9 V − 2 V) ÷ 20 mA = 350 Ω',
    ].join('\n'),
  );
});

// 350 Ω lies between 330 and 360 (E24), 348 and 365 (E48), 348 and 357 (E96), as listed on
// Wikipedia, "E series of preferred numbers".
test('led-resistor-calc: every series', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-supply', '9');
  await page.fill('#in-forward_voltage', '2');
  await page.fill('#in-current', '20 mA');
  for (const [series, texts] of [
    ['E12', ['Nearest E12 value (±10%): 330 Ω', 'Next higher E12 value: 390 Ω']],
    ['E24', ['Nearest E24 value (±5%): 360 Ω']],
    ['E48', ['Nearest E48 value (±2%): 348 Ω', 'Next higher E48 value: 365 Ω']],
    ['E96', ['Nearest E96 value (±1%): 348 Ω', 'Next higher E96 value: 357 Ω']],
  ] as [string, string[]][]) {
    await page.selectOption('#in-e_series', series);
    for (const text of texts) await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

// Three LEDs of 1.8 V at 20 mA on 9 V: 180 Ω, https://lastminuteengineers.com/led-series-resistor-calculator/
test('led-resistor-calc: deep link', async ({ page }) => {
  const query = new URLSearchParams({ supply: '9 V', forward_voltage: '1.8 V', current: '20 mA', leds: '3', e_series: 'E96' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Resistor: 180 Ω', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('3 LEDs in series, 3 × 1.8 V = 5.4 V');
});

test('led-resistor-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool led-resistor-calc \"12 V\" 'forward_voltage=2 V' 'current=20 mA'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  // Printed on the Firgelli page: 500 Ω and 200 mW.
  await expect(page.locator(out)).toContainText('Resistor: 500 Ω', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Power in the resistor: 200 mW');
});

test('led-resistor-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    // https://www.inchcalculator.com/led-resistor-calculator: 150 Ω
    ['Red LED on 5 V', 'Nearest E24 value (±5%): 150 Ω gives 20 mA (exactly the calculated value)'],
    ['Red LED on a 9 V battery, E12', 'Next higher E12 value: 390 Ω'],
    // By hand: (12 − 9.6) ÷ 0.02 = 120, (14.5 − 2.1) ÷ 0.01 = 1240
    ['3 white LEDs on 12 V', 'Resistor: 120 Ω'],
    ['Indicator in a car, 14.5 V', 'Resistor: 1.24 kΩ'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('led-resistor-calc: number of LEDs and too little voltage', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-supply', '12 V');
  await page.fill('#in-forward_voltage', '3.2 V');
  await page.fill('#in-current', '20 mA');
  for (const [leds, text] of [
    ['4', 'At most 3 of these LEDs can be in series here'],
    ['3', 'Resistor: 120 Ω'],
    ['', 'Resistor: 440 Ω'],
    ['0', 'whole number from 1 to 100'],
    ['2.5', 'whole number from 1 to 100'],
    ['101', 'whole number from 1 to 100'],
  ]) {
    await page.fill('#in-leds', leds);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  // By hand: (1000 − 320) ÷ 0.02 = 34000
  await page.fill('#in-leds', '100');
  await page.fill('#in-supply', '1000');
  await expect(result).toContainText('Resistor: 34 kΩ');
  await expect(result).toContainText('dangerous to touch');
  await page.fill('#in-leds', '3');
  await page.fill('#in-supply', '10 V');
  await expect(result).toContainText('Only 0.4 V is left for the resistor');
});

test('led-resistor-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const fill = async (field: string, cases: [string, string][]) => {
    for (const [value, text] of cases) {
      await page.fill(`#in-${field}`, value);
      await expect(result).toContainText(text, { timeout: 15000 });
    }
  };
  await page.fill('#in-supply', '12 V');
  await page.fill('#in-forward_voltage', '2 V');
  await fill('current', [
    ['20', '20 has no unit and was read as 20 mA'],
    ['0.02', 'Write 0.02 A (20 mA) or 0.02 mA'],
    ['1,500 mA', 'could be 1500 or 1.500'],
    ['20 MA', 'For milliamps write 20 mA'],
    ['1 W', 'is a power'],
    ['20 A', 'check the unit'],
    ['é', 'is not a value'],
    ['9'.repeat(101), 'at most 100 characters'],
    ['0.02 A', 'Resistor: 500 Ω'],
  ]);
  await fill('forward_voltage', [
    ['red', '1.8 to 2.1 V is usual'],
    ['1.8-2.2 V', 'typical value from the datasheet'],
    ['2,1', '2,1 was read as 2.1'],
    ['-2', 'without the minus sign'],
    ['2', 'Resistor: 500 Ω'],
  ]);
  await fill('supply', [
    ['11 - 14.5 V', 'the highest voltage'],
    ['12 VAC', 'for DC only'],
    ['500 MV', 'For millivolts write 500 mV'],
    ['3V3', 'Supply: 3.3 V'],
  ]);
});

// In capitals, mA would read MA, which the tool refuses.
test('led-resistor-calc: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  for (const name of ['supply', 'forward_voltage', 'current', 'leds', 'e_series']) {
    await expect(page.locator(`label[for="in-${name}"]`)).toHaveCSS('text-transform', 'none');
  }
});
