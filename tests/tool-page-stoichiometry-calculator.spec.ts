import { test, expect } from './fixtures';

const url = '/tools/stoichiometry-calculator/';
const out = '#tool-output';

// 10 g ÷ 2.016 g/mol × 18.015 g/mol = 89.36 g; 100 g − 10 ÷ 4.032 × 31.998 g = 20.64 g
test('stoichiometry-calculator: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-equation', 'H2 + O2 -> H2O');
  await page.fill('#in-amounts', '10 g H2\n100 g O2');
  await page.fill('#in-actual_yield', '80 g');
  await expect(page.locator(out)).toContainText('Percent yield', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Balanced equation: 2H₂ + O₂ → 2H₂O',
      '(It was not balanced as entered. The balanced form is used.)',
      '',
      'Limiting reagent: H₂',
      '',
      'Percent yield of H₂O: 89.53 %',
      '  Actual: 80 g = 4.44074 mol',
      '  Theoretical: 89.3601 g = 4.96032 mol',
      '',
      'Reactants',
      '  H₂',
      '    Start: 10 g = 4.96032 mol',
      '    Used: all of it',
      '  O₂',
      '    Start: 100 g = 3.1252 mol',
      '    Used: 79.3601 g = 2.48016 mol',
      '    Left: 20.6399 g = 0.645037 mol',
      '',
      'Products (theoretical yield)',
      '  H₂O',
      '    Formed: 89.3601 g = 4.96032 mol',
      '',
      'Moles ÷ coefficient (the smallest limits)',
      '  H₂: 4.96032 ÷ 2 = 2.48016',
      '  O₂: 3.1252 ÷ 1 = 3.1252',
      '',
      'Molar masses',
      '  H₂: 2.016 g/mol',
      '  O₂: 31.998 g/mol',
      '  H₂O: 18.015 g/mol',
    ].join('\n'),
  );
});

// OpenStax Chemistry 2e, example 9.19: 8.88 g Ga gives 4.94 L H2 at 27 °C and 723 torr.
test('stoichiometry-calculator: deep link', async ({ page }) => {
  const query = new URLSearchParams({
    equation: 'Ga(s) + HCl(aq) -> GaCl3(aq) + H2(g)',
    amounts: '8.88 g Ga',
    gas_temperature: '27 °C',
    gas_pressure: '723 torr',
  });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('Balanced equation: 2Ga(s) + 6HCl(aq) → 2GaCl₃(aq) + 3H₂(g)', { timeout: 15000 });
  await expect(result).toContainText('= 4.94606 L of gas');
  await expect(result).toContainText('Gas volumes: at 27 °C and 723 torr');
  await expect(result).toContainText('No amount was entered for HCl(aq)');
});

test('stoichiometry-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    // 28.0 ÷ 28.014 × 2 × 17.031 = 34.04 g; 25 ÷ 34.045 = 73.43 %
    ['Limiting reagent and percent yield', 'Percent yield of NH₃: 73.43 %'],
    // 5 g ÷ 65.38 = 0.0765 mol Zn < 0.2 mol HCl ÷ 2
    ['Solution and gas: zinc in acid', 'Limiting reagent: Zn(s)'],
    // OpenStax example 4.10: 22 g NaOH
    ['What is needed for 16 g of product', 'Needed: 21.9465'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('stoichiometry-calculator: the link for the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Limiting reagent: H₂', { timeout: 15000 });
});

test('stoichiometry-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-equation', 'Mg + HCl -> MgCl2 + H2');
  for (const [amounts, text] of [
    ['1,500 g Mg', 'could be 1500 or 1.5'],
    ['1 100 g Mg\n2 200 g HCl', 'could be the number 1100 or two numbers'],
    ['1.5 x 10-3 mol Mg', 'read as 0.0015, with -3 as the exponent of 10'],
    ['10gMg', 'Write 10 g Mg.'],
    ['10 Mg', 'For milligrams write mg'],
    ['5 L HCl', 'For a gas write 5 L HCl gas'],
    ['0.5 L 2 m HCl', 'metre or molality'],
    ['10 g HCl solution', 'not the mass of HCl'],
    ['10-3 mol HCl', 'range or a lost superscript'],
    ['10 g MgCl2; 5 g HCl', 'put it in actual_yield'],
    ['12,5 g Mg', 'read as 12.5, with a decimal comma'],
    ['5 L H2; 5 g Mg', 'H2 is a product'],
  ]) {
    await page.fill('#in-amounts', amounts);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-amounts', '10 g Mg');
  await page.fill('#in-actual_yield', '50 g MgCl2');
  await expect(result).toContainText('Warning: the percent yield is above 100');
});

test('stoichiometry-calculator: gas pressure, mass numbers and the same substance twice', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-equation', 'H2 + O2 -> H2O');
  await page.fill('#in-amounts', '5 L H2');
  await page.fill('#in-gas_pressure', '1,5 atm');
  await expect(result).toContainText('"1,5" was read as 1.5, with a decimal comma', { timeout: 15000 });
  await page.fill('#in-gas_pressure', '50 mpa');
  await expect(result).toContainText('m is milli and M is mega');
  await page.fill('#in-gas_pressure', '1 atm');
  // CIAAW: no standard atomic weight; 97 and 98 are the most stable isotopes
  await page.fill('#in-equation', 'Tc + O2 -> TcO2');
  await page.fill('#in-amounts', '1 mol Tc');
  await expect(result).toContainText('the mass number of one of the most stable isotopes was used: 98 for Tc.');
  await page.fill('#in-equation', 'H2O -> H2O');
  await page.fill('#in-amounts', '1 g H2O');
  await expect(result).toContainText('H2O is on both sides of the arrow');
});
