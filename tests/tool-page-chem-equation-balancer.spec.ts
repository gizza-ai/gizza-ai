import { test, expect, fillLarge } from './fixtures';

const url = '/tools/chem-equation-balancer/';
const out = '#tool-output';

// OpenStax Chemistry 2e, 4.1: 2C2H6 + 7O2 -> 6H2O + 4CO2
test('chem-equation-balancer: exact result text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-equation', 'C2H6 + O2 -> H2O + CO2');
  await expect(page.locator(out)).toContainText('2C₂H₆ + 7O₂ → 6H₂O + 4CO₂', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      '2C₂H₆ + 7O₂ → 6H₂O + 4CO₂',
      '',
      'Reactants',
      '  2 C₂H₆',
      '  7 O₂',
      '',
      'Products',
      '  6 H₂O',
      '  4 CO₂',
      '',
      'Check: the same on both sides',
      '  C: 4',
      '  H: 12',
      '  O: 14',
    ].join('\n'),
  );
});

// OpenStax Chemistry 2e, 17.1: H2O + 2MnO4- + Br- -> 2MnO2 + BrO3- + 2OH-
test('chem-equation-balancer: deep link in basic solution', async ({ page }) => {
  await page.goto(`${url}?equation=${encodeURIComponent('MnO4- + Br- -> MnO2 + BrO3-')}&medium=basic`);
  await expect(page.locator(out)).toContainText('2MnO₄⁻ + Br⁻ + H₂O → 2MnO₂ + BrO₃⁻ + 2OH⁻', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('charge: -3');
  await expect(page.locator(out)).toContainText('Added H₂O and OH⁻ for basic solution.');
});

test('chem-equation-balancer: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: 'Redox in acid' }).click();
  await expect(result).toContainText('MnO₄⁻ + 5Fe²⁺ + 8H⁺ → Mn²⁺ + 5Fe³⁺ + 4H₂O', { timeout: 15000 });
  await page.getByRole('button', { name: 'Half-reaction' }).click();
  await expect(result).toContainText('Cr₂O₇²⁻ + 14H⁺ + 6e⁻ → 2Cr³⁺ + 7H₂O');
  await expect(result).not.toContainText('Added');
  await page.getByRole('button', { name: 'Precipitation with states' }).click();
  await expect(result).toContainText('CaCl₂(aq) + 2AgNO₃(aq) → Ca(NO₃)₂(aq) + 2AgCl(s)');
  await page.getByRole('button', { name: 'Combustion of ethane' }).click();
  await expect(result).toContainText('2C₂H₆ + 7O₂ → 4CO₂ + 6H₂O');
  // ChemTeam, Redox-FourEquations, answer to problem 4
  await page.getByRole('button', { name: 'Large coefficients' }).click();
  await expect(result).toContainText(
    '10K₄Fe(CN)₆ + 122KMnO₄ + 299H₂SO₄ → 162KHSO₄ + 5Fe₂(SO₄)₃ + 122MnSO₄ + 60HNO₃ + 60CO₂ + 188H₂O',
  );
});

test('chem-equation-balancer: checks entered coefficients', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-equation', '2H2 + O2 -> 2H2O');
  await expect(result).toContainText('The equation was already balanced as entered.', { timeout: 15000 });
  await page.fill('#in-equation', 'H2 + 1/2 O2 -> H2O');
  await expect(result).toContainText('They were changed to the smallest whole numbers.');
  await page.fill('#in-equation', '2H2 + O2 -> H2O');
  await expect(result).toContainText('do not balance the equation');
  await expect(result).toContainText('2H₂ + O₂ → 2H₂O');
});

test('chem-equation-balancer: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [equation, message] of [
    ['Fe + O2', 'There is no arrow'],
    ['C + O2 -> CO + CO2', '2C + O2 -> 2CO; C + O2 -> CO2'],
    ['CH4 -> CO2 + H2O', 'It balances if you add O2: CH4 + 2O2 -> CO2 + 2H2O'],
    ['Al + O2- -> Al2O3', 'write O^2- or O2^-'],
    ['CH4 + O2 -> CO2 + H20', 'Water is H2O, not H20'],
    ['é + O2 -> 😀', '"é" is not expected'],
  ]) {
    await page.fill('#in-equation', equation);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
});

test('chem-equation-balancer: size limit', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-equation', `H2 + ${' '.repeat(1986)}O2 -> H2O`.slice(0, 2001).padEnd(2001));
  await expect(page.locator(out)).toContainText('longer than 2000 characters', { timeout: 15000 });
  await fillLarge(page, '#in-equation', `H2 + O2 ->${' '.repeat(1987)}H2O`);
  await expect(page.locator(out)).toContainText('2H₂ + O₂ → 2H₂O');
});
