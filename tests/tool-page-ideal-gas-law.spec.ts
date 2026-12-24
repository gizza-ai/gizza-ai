import { test, expect } from './fixtures';

const url = '/tools/ideal-gas-law/';
const out = '#tool-output';

// Python 3: 5 / 31.998 * 8.31446261815324 * 298.15 / 10 = 38.736125 kPa
test('ideal-gas-law: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-volume', '10 L');
  await page.fill('#in-temperature', '25 °C');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-molar_mass', 'O2');
  await page.fill('#in-amount', '5 g');
  await expect(page.locator(out)).toContainText('38.7361 kPa', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Pressure (absolute): 38.7361 kPa',
      '= 0.382296 atm',
      '= 0.387361 bar',
      '= 290.545 mmHg',
      '= 5.6182 psi',
      '= 38736.1 Pa',
      '',
      'Volume: 10 L',
      'Amount: 0.15626 mol',
      'Temperature: 25 °C = 298.15 K',
      'Molar mass: 31.998 g/mol (O2: 2 oxygen)',
      'Mass: 5 g',
      'Density: 0.5 g/L (= kg/m³)',
      'Molar volume: 63.996 L/mol',
      'Molecules: 9.41018e22',
      '',
      'Calculation:',
      'n = m ÷ M = 5 g ÷ 31.998 g/mol = 0.15626 mol',
      'P = n × R × T ÷ V = 0.15626 mol × 8.314462618 × 298.15 K ÷ 10 L = 38.7361 kPa',
      'R = 8.314462618 L·kPa/(mol·K)',
    ].join('\n'),
  );
});

// CODATA 2022: 22.710 954 64 L/mol at 273.15 K and 100 kPa.
test('ideal-gas-law: deep link', async ({ page }) => {
  const query = new URLSearchParams({ pressure: '1 bar', volume: 'solve', amount: '1 mol', temperature: '0 °C' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Volume: 22.711 L', { timeout: 15000 });
});

// Python 3: 2 * 8.31446261815324 * 298.15 / 101.325 = 48.9308 L
test('ideal-gas-law: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool ideal-gas-law');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Volume: 48.9308 L', { timeout: 15000 });
});

test('ideal-gas-law: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    // CODATA 2022: 22.413 969 54 L/mol
    ['Volume of 1 mol at 0 °C and 1 atm', 'Volume: 22.414 L'],
    ['Pressure of 5 g of O2 in 10 L', 'Pressure (absolute): 38.7361 kPa'],
    // The others: Python 3 with the exact unit definitions.
    ['Air in a tire at 32 psig', 'Amount: 1.49051 mol= 43.1718 g'],
    ['Temperature of 0.5 mol', 'Temperature: 288.654 K= 15.504 °C'],
    // OpenStax Chemistry 2e, example 9.12: 42.0 g/mol
    ['Molar mass of an unknown gas', 'Molar mass: 42.0389 g/mol'],
    ['Density of CO2', 'Density: 1.82951 g/L'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect
      .poll(async () => ((await page.locator(out).textContent()) ?? '').replace(/\n/g, ''), { timeout: 15000 })
      .toContain(text);
  }
});

test('ideal-gas-law: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-volume', '1 L');
  await page.fill('#in-temperature', '25 °C');
  for (const [pressure, text] of [
    ['1', 'Write for example 1 atm, 1 kPa, 1 bar or 1 Pa'],
    ['101,325 Pa', 'could be 101325 or 101.325'],
    ['5 mpa', 'Write 5 MPa or 5 mPa'],
    ['STP', 'more than one definition'],
    ['32 psi', 'write 32 psig'],
    ['32 psig', '321.957 kPa absolute'],
    ['12,5 kPa', '12,5 was read as 12.5'],
    ['-1 atm', 'cannot be negative'],
    ['0 atm', 'pressure is 0'],
    ['é', 'is not a number with a unit'],
    ['9'.repeat(101), 'at most 100 characters'],
    ['200 bar', '1% or much more'],
  ]) {
    await page.fill('#in-pressure', pressure);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-pressure', '1 atm');
  for (const [temperature, text] of [
    ['25', 'Write for example 25 °C, 25 K or 25 °F'],
    ['-300 °C', 'below absolute zero'],
    ['-40 °F', '-40 °F = 233.15 K'],
  ]) {
    await page.fill('#in-temperature', temperature);
    await expect(result).toContainText(text);
  }
  await page.fill('#in-volume', '');
  for (const [amount, molarMass, text] of [
    ['5', 'O2', 'Write 5 mol or 5 g'],
    ['5 g', '', 'molar mass is missing'],
    ['5 g', 'O', 'Write O2'],
    ['5', '', '5 has no unit and was read as 5 mol'],
  ]) {
    await page.fill('#in-amount', amount);
    await page.fill('#in-molar_mass', molarMass);
    await expect(result).toContainText(text);
  }
  for (const [volume, text] of [
    ['5 gal', 'Write 5 US gal or 5 UK gal'],
    ['5 ML', 'Write 5 mL'],
  ]) {
    await page.fill('#in-volume', volume);
    await expect(result).toContainText(text);
  }
});

// In capitals, mL would read ML, which the tool refuses.
test('ideal-gas-law: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  for (const name of ['pressure', 'volume', 'amount', 'temperature', 'molar_mass']) {
    await expect(page.locator(`label[for="in-${name}"]`)).toHaveCSS('text-transform', 'none');
  }
});
