import { test, expect } from './fixtures';

const url = '/tools/molarity-calc/';
const out = '#tool-output';

// OpenStax Chemistry 2e, example 3.17: 0.250 L of 5.30 M NaCl (58.44 g/mol) contains 77.4 g.
test('molarity-calc: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-molarity', '5.30 M');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-molar_mass', '58.44');
  await page.fill('#in-volume', '0.250 L');
  await expect(page.locator(out)).toContainText('Mass: 77.433 g', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Mass: 77.433 g',
      '',
      'Molarity: 5.3 M',
      'Volume of solution: 250 mL',
      'Amount: 1.325 mol',
      'Molar mass: 58.44 g/mol',
      'Mass concentration: 309.732 g/L (= mg/mL)',
      '',
      'Calculation: mass = molarity × volume × molar mass = 5.3 mol/L × 0.25 L × 58.44 g/mol = 77.433 g',
      '',
      'To prepare it: Dissolve 77.433 g in less solvent than you need, then fill up to 250 mL of solution.',
    ].join('\n'),
  );
});

// OpenStax Chemistry 2e, example 3.16: 25.2 g of acetic acid in 0.500 L is 0.839 M.
test('molarity-calc: deep link', async ({ page }) => {
  const query = new URLSearchParams({ molarity: 'solve', mass: '25.2 g', volume: '0.500 L', molar_mass: 'CH₃CO₂H' });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('Molarity: 0.839273 M', { timeout: 15000 });
  await expect(result).toContainText('Molar mass: 60.052 g/mol (CH3CO2H: 2 carbon, 4 hydrogen, 2 oxygen)');
});

test('molarity-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool molarity-calc \"0.5 M\" 'mass=solve' 'volume=500 mL' 'molar_mass=NaCl'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Mass: 14.6099 g', { timeout: 15000 });
});

test('molarity-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Weigh NaCl for 500 mL of 0.5 M', 'Mass: 14.6099 g'],
    ['Molarity of 25.2 g in 0.5 L', 'Molarity: 0.839273 M'],
    // Python decimal: 5 / 350.4 / 0.01 = 1.426941 mL
    ['Volume for 5 mg at 10 mM', 'Volume of solution: 1.42694 mL'],
    ['1 mg/mL of a 150 kDa antibody', 'Molarity: 6.66667 µM'],
    // 0.025 mol × 249.677 g/mol
    ['Copper sulfate with its water', 'Mass: 6.24193 g'],
    // OpenStax Chemistry 2e, example 3.14: 0.375 M
    ['0.133 mol in 355 mL', 'Molarity: 0.374648 M'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('molarity-calc: molar mass, amount, and missing values', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-molarity', '0.2 M');
  await page.fill('#in-volume', '250 mL');
  await expect(result).toContainText('Amount: 50 mmol (0.05 mol)', { timeout: 15000 });
  await expect(result).toContainText('Without a molar mass only the amount');
  await page.fill('#in-mass', '5.55 g');
  await expect(result).toContainText('Molar mass: 111 g/mol');
  await page.fill('#in-molar_mass', 'CaCl2');
  await expect(result).toContainText('nothing to calculate');
  await page.fill('#in-volume', '');
  // Python decimal: 5.55 / (40.078 + 2 × 35.45) / 0.2 = 0.2500495
  await expect(result).toContainText('Volume of solution: 250.05 mL');
  await page.fill('#in-molar_mass', '');
  await expect(result).toContainText('The molar mass is missing');
});

test('molarity-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [volume, molarMass, text] of [
    ['250', 'NaCl', 'Write 250 mL or 250 L'],
    ['2', 'NaCl', '2 has no unit and was read as 2 L'],
    ['1,500 mL', 'NaCl', 'could be 1500 or 1.500'],
    ['12,5 mL', 'NaCl', '12,5 was read as 12.5'],
    ['5 ML', 'NaCl', 'If you mean mL, write mL'],
    ['1 500 mL', 'NaCl', 'without spaces'],
    ['1 gal', 'NaCl', 'US and the UK'],
    ['1 L', 'CO', '1 carbon, 1 oxygen'],
    ['1 L', 'Co', '1 cobalt'],
    ['1 L', 'CUSO4', 'Write Cu if you mean that element'],
    ['1 L', 'H20', 'write O, such as H2O'],
    ['1 L', 'Tris', 'Names and abbreviations'],
    ['-1 L', 'NaCl', 'cannot be negative'],
    ['0 L', 'NaCl', 'volume is 0'],
    ['é', 'NaCl', 'is not a number with a unit'],
    ['9'.repeat(101), 'NaCl', 'at most 100 characters'],
  ]) {
    await page.fill('#in-molarity', '1 M');
    await page.fill('#in-volume', volume);
    await page.fill('#in-molar_mass', molarMass);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-volume', '1 L');
  await page.fill('#in-molar_mass', 'NaCl');
  for (const [molarity, text] of [
    ['0.5 m', 'could be molality'],
    ['5 mg/mL', 'enter mass 5 mg and volume 1 mL'],
    ['50', 'Write 50 mM or 50 M'],
    ['50 uM', 'Mass: 2.92199 mg'],
  ]) {
    await page.fill('#in-molarity', molarity);
    await expect(result).toContainText(text);
  }
});

// In capitals, mM would read MM, which the tool refuses.
test('molarity-calc: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  for (const name of ['molarity', 'mass', 'volume', 'molar_mass']) {
    await expect(page.locator(`label[for="in-${name}"]`)).toHaveCSS('text-transform', 'none');
  }
});
