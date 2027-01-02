import { test, expect, fillLarge } from './fixtures';

const url = '/tools/empirical-formula/';
const out = '#tool-output';

// OpenStax Chemistry 2e, example 3.11: 34.97 g Fe and 15.03 g O are Fe2O3.
test('empirical-formula: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-composition', 'Fe 34.97 g, O 15.03 g');
  await expect(page.locator(out)).toContainText('Empirical formula: Fe2O3', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Empirical formula: Fe2O3',
      '',
      'Empirical formula mass: 159.687 g/mol',
      '',
      'Elements: iron, oxygen',
      '',
      'Moles and their ratio',
      '   Moles    Ratio   × 2     Atoms',
      'Fe 0.6262   1.000   2.000   2',
      'O  0.93943  1.500   3.000   3',
      '',
      'Check: percent by mass',
      '   Entered  Formula  Difference',
      'Fe 69.94    69.94    0.00',
      'O  30.06    30.06    0.00',
    ].join('\n'),
  );
});

// OpenStax Chemistry 2e, example 3.13: nicotine is C10H14N2.
test('empirical-formula: deep link', async ({ page }) => {
  const query = new URLSearchParams({ composition: 'C 74.02%, H 8.710%, N 17.27%', molar_mass: '162.3' });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('Empirical formula: C5H7N', { timeout: 15000 });
  await expect(result).toContainText('Molecular formula: C10H14N2');
  await expect(result).toContainText('so 2 × the empirical formula (162.236 g/mol)');
});

test('empirical-formula: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool empirical-formula "C 40.0%, H 6.71%, O 53.28%"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Molecular formula: C6H12O6', { timeout: 15000 });
});

test('empirical-formula: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Glucose from percent', 'Molecular formula: C6H12O6'],
    ['Iron oxide from grams', 'Empirical formula: Fe2O3'],
    ['Caffeine, four elements', 'Molecular formula: C8H10N4O2'],
    ['One element is the rest', 'Molecular formula: C2H4Cl2'],
    ['Table sugar, ratio 1.09', 'Molecular formula: C12H22O11'],
    ['Burnt magnesium, measured', 'Empirical formula: MgO'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('empirical-formula: unclear input is refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [composition, text] of [
    ['CO 27.3%, O 72.7%', 'could be Co (cobalt)'],
    ['C 40.0%, H 6.71%', '53.29 % is missing'],
    ['Fe 34.97, O 15.03', 'have no unit and add up to 50'],
    ['Fe 1,500 mg, O 645 mg', 'could be 1500 or 1.500'],
    ['C6H12O6', 'looks like a formula'],
    ['CO2 1.466 g, H2O 0.600 g', 'For combustion analysis'],
    ['Mg 2.43 g, O 1.50 g', 'Mg 1.066, O 1'],
    ['C 45%, H 5%, O 50%', 'Not certain'],
    ['C 60%, O rest', 'has so few digits'],
    ['C 40.0 Mg, H 6.71 Mg, O 53.28 Mg', 'For milligrams write mg in small letters'],
    ['Na 39.34%, Cl 60.66%', 'ClNa (Hill order), or NaCl in your order'],
    ['C\n40.0\nH\n6.7\nO\n53.3', 'Empirical formula: CH2O'],
    ['é 5%', 'is not an element'],
    ['NaCl 39.34 60.66', 'write Na and Cl separately'],
    // Heavy water: 2 × 2.014 / (2 × 2.014 + 15.999) = 20.11 % D. H 10.07 g is 20.11 g × 0.5005.
    ['D 20.11%, O 79.89%', 'multiply its mass by 0.5005'],
    ['deuterium 20.11%, O 79.89%', 'multiply its mass by 0.5005'],
    ['H 10.07 g, O 79.89 g', 'Empirical formula: H2O'],
    // Nonane, C9H20, with errors below 0.3 points: C4H9 was shown without a note.
    ['C 84.08%, H 15.88%', 'C9H20'],
    // (1 / 238.03) / (1e-9 / 1.008), with IUPAC weights.
    ['U 1 g, H 1e-9 g', 'there are 4.235e6 atoms of U for each atom of H'],
  ]) {
    await page.fill('#in-composition', composition);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await fillLarge(page, '#in-composition', 'C 1% '.repeat(401));
  await expect(result).toContainText('at most 2000 characters');
});

test('empirical-formula: molar mass and tolerance', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-tolerance')).toHaveValue('0.4');
  await page.fill('#in-composition', 'C 40.0%, H 6.71%, O 53.28%');
  await page.fill('#in-molar_mass', '45');
  await expect(result).toContainText('No molecular formula', { timeout: 15000 });
  await page.fill('#in-molar_mass', '1,802');
  await expect(result).toContainText('could be 1802 or 1.802');
  await page.fill('#in-molar_mass', '40.57 g for 0.25 mol');
  await expect(result).toContainText('40.57 g ÷ 0.25 mol = 162.3 g/mol');
  await page.fill('#in-molar_mass', '');
  await expect(result).toContainText('Empirical formula: CH2O');
  await page.fill('#in-tolerance', '6');
  await expect(result).toContainText('tolerance must be from 0.1 to 5');
  await page.fill('#in-tolerance', '');
  await expect(result).toContainText('Empirical formula: CH2O');
  await page.fill('#in-composition', '');
  await expect(result).toHaveText('');
});

// Formulas and molar masses of LSD and cocaine from PubChem; the percentages have errors below 0.3 points.
test('empirical-formula: measured data', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-composition', 'C 74.29%, H 7.49%, N 12.96%, O 4.92%');
  await page.fill('#in-molar_mass', '323.44');
  await expect(result).toContainText('Molecular formula: C20H25N3O', { timeout: 15000 });
  await expect(result).not.toContainText('Not certain');
  await page.fill('#in-molar_mass', '');
  await page.fill('#in-composition', 'C 67.32%, H 7.27%, N 4.59%, O 21.30%');
  await expect(result).toContainText('Empirical formula: C17H21NO4');
  await page.fill('#in-composition', 'H 11.19%, O 88.81%');
  await page.fill('#in-molar_mass', '18 kg/mol');
  await expect(result).toContainText('972 to 1026 are possible');
  await expect(result).not.toContainText('tolerance');
});

// The tables have columns, so no row may wrap on a phone.
test('empirical-formula: tables fit on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 800 });
  await page.goto(url);
  await page.getByRole('button', { name: 'Table sugar, ratio 1.09', exact: true }).click();
  const result = page.locator(out);
  await expect(result).toContainText('× 11', { timeout: 15000 });
  const fits = await result.evaluate((el) => {
    const style = getComputedStyle(el);
    const ctx = document.createElement('canvas').getContext('2d')!;
    ctx.font = `${style.fontSize} ${style.fontFamily}`;
    const room = el.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    const rows = el.textContent!.split('\n').filter((l) => /^( {3}|[A-Z][a-z]? +\d)/.test(l));
    return { count: rows.length, wide: rows.filter((l) => ctx.measureText(l).width > room) };
  });
  expect(fits).toEqual({ count: 8, wide: [] });
  await page.setViewportSize({ width: 1280, height: 720 });
});
