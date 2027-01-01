import { test, expect, fillLarge } from './fixtures';

const url = '/tools/unit-calculator/';
const out = '#tool-output';

// GNU units 2.24: 5 km + 3 mi = 9828.032 m.
test('unit-calculator: a sum in two units', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expression', '5 km + 3 mi in m');
  await expect(page.locator(out)).toContainText('= 9828.032 m', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      '= 9828.032 m',
      '',
      'Read as: (5 km + 3 mi) → m',
      'Quantity: length, m',
      '',
      'Units',
      '  1 km (kilometre) = 1000 m',
      '  1 mi (mile) = 1609.344 m',
      '  1 m (metre): base unit',
    ].join('\n'),
  );
});

// NIST SP 811: 1 gal (US) = 3.785411784 L, 1 gal (imperial) = 4.54609 L.
test('unit-calculator: target field, US and imperial, digits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-expression', '1 gal');
  await page.fill('#in-to', 'L');
  await expect(result).toContainText('= 3.785411784 L', { timeout: 15000 });
  await expect(result).toContainText('“gal” was read as US gal');
  await page.selectOption('#in-measures', 'imperial');
  await expect(result).toContainText('= 4.54609 L');
  await page.fill('#in-digits', '3');
  await expect(result).toContainText('≈ 4.55 L');
  await page.fill('#in-digits', '30');
  await expect(result).toContainText('= 4.54609 L');
  await page.fill('#in-digits', '31');
  await expect(result).toContainText('from 1 to 30');
});

test('unit-calculator: deep link', async ({ page }) => {
  const query = new URLSearchParams({ expression: '1 kWh / 230 V in Ah', digits: '4' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('≈ 4.348 Ah', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Read as: 1 kWh / (230 V) → Ah');
});

test('unit-calculator: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool unit-calculator');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText(/^[=≈] \d/, { timeout: 15000 });
});

test('unit-calculator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['5 km + 3 mi in m', '= 9828.032 m'],
    ['60 mph * 2.5 h', '= 150 mi'],
    ['1 kWh / 230 V in Ah', '≈ 4.34782608696 Ah'],
    ['1.75 m in ft + in', '≈ 5 ft 8.898 in'],
    ['30 mpg in L/100 km', '≈ 7.84 L/(100 km)'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('unit-calculator: unclear input is refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [expression, text] of [
    ['5 km + 3 kg', 'cannot add 3 kg (mass, kg) to 5 km (length, m)'],
    ['1/2 m', 'write brackets: 1/(2 m)'],
    ['1 / 2 m', 'write (1/2) m or 1/(2 m)'],
    ['5 in cm', '= 12.7 cm'],
    ['1 ton in kg', 'short ton'],
    ['1 mw in W', 'MW (megawatt) or mW (milliwatt)'],
    ['20 degC + 5 degC', '293.15 K + 5 delta_degC in degC'],
    ['25 °C in °F', '= 77 °F'],
    ['1,5 m', 'write decimals with a point'],
    ['50 ft lb in N m', 'for the force write lbf'],
    ['é😀 5', 'unknown unit “é”'],
    // (1 + 1/n)^n tends to e, OEIS A001113.
    ['(1+1e-20)^(1e20)', '≈ 2.71828182846'],
    ['1/2 pi', 'write brackets: 1/(2 pi)'],
    ['1 / 2 pi', 'write (1/2) pi or 1/(2 pi)'],
    ['5 km in m in cm', 'only one conversion is possible'],
    ['50 Hz * 2 pi in rad/s', 'as in 2 pi rad'],
    ['12 V / 4 ohm', '= 3 A'],
    ['5 am', 'read as attometres'],
    ['1 troy oz in g', '= 31.1034768 g'],
  ]) {
    await page.fill('#in-expression', expression);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await fillLarge(page, '#in-expression', `1 m${'+1 m'.repeat(499)}`);
  await expect(result).toContainText('= 500 m');
  await fillLarge(page, '#in-expression', '1'.repeat(2001));
  await expect(result).toContainText('the limit is 2000');
});

test('unit-calculator: nothing is wider than a phone', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 800 });
  await page.goto(url);
  await page.fill('#in-expression', `1 m${'*1 kg'.repeat(60)}`);
  await expect(page.locator(out)).toContainText('= 1 m·kg^60', { timeout: 15000 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
  await page.setViewportSize({ width: 1280, height: 720 });
});
