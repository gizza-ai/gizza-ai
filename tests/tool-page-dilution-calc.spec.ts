import { test, expect } from './fixtures';

const url = '/tools/dilution-calc/';
const out = '#tool-output';

// OpenStax Chemistry 2e, example 3.21: 0.314 L of 1.59 M KOH for 5.00 L of 0.100 M.
test('dilution-calc: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-stock_concentration', '1.59 M');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-final_concentration', '0.100 M');
  await page.fill('#in-final_volume', '5.00 L');
  await expect(page.locator(out)).toContainText('Stock volume: 314.465 mL', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Stock volume: 314.465 mL',
      '',
      'Solvent to add: 4.68553 L',
      'Final volume: 5 L',
      'Stock concentration: 1.59 M',
      'Final concentration: 0.1 M',
      'Dilution factor: 15.9 (1 part of stock + 14.9 parts of solvent)',
      '',
      'Calculation: stock volume = final volume × final concentration ÷ stock concentration = 5 L × 0.1 M ÷ 1.59 M = 314.465 mL',
      '',
      'To prepare it: Take 314.465 mL of the stock and fill up to a final volume of 5 L with solvent. That is about 4.68553 L of solvent.',
    ].join('\n'),
  );
});

// OpenStax Chemistry 2e, example 3.19: 0.850 L of 5.00 M diluted to 1.80 L is 2.36 M.
test('dilution-calc: deep link', async ({ page }) => {
  const query = new URLSearchParams({ stock_concentration: '5.00 M', stock_volume: '0.850 L', final_concentration: 'solve', final_volume: '1.80 L' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Final concentration: 2.36111 M', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Solvent to add: 950 mL');
});

test('dilution-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool dilution-calc \"5 M\" 'stock_volume=solve' 'final_concentration=0.1 M' 'final_volume=100 mL'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Stock volume: 2 mL', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Solvent to add: 98 mL');
});

test('dilution-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text, solvent] of [
    ['100 mL of 0.1 M from 5 M', 'Stock volume: 2 mL', '98 mL'],
    ['Dilute 50 mL of 5 M to 1 M', 'Final volume: 250 mL', '200 mL'],
    // OpenStax Chemistry 2e, example 3.19, check your learning: 0.102 M
    ['Concentration after dilution', 'Final concentration: 0.102 M', '475 mL'],
    // York Region Public Health, bleach table: 50 mL + 450 mL
    ['1:10 dilution, 500 mL', 'Stock volume: 50 mL', '450 mL'],
    // 1000 mL ÷ 52.5
    ['5.25% bleach to 1000 ppm', 'Stock volume: 19.0476 mL', '980.952 mL'],
    ['50x buffer to 1x', 'Stock volume: 20 mL', '980 mL'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(out)).toContainText(`Solvent to add: ${solvent}`);
  }
});

test('dilution-calc: a half-filled form gets a hint, a full one an error', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-stock_concentration', '5 M');
  await page.fill('#in-stock_volume', '10 mL');
  await expect(result).toHaveText('One more value is needed: the final concentration or the final volume.', { timeout: 15000 });
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-final_concentration', '1 M');
  await expect(result).toContainText('Final volume: 50 mL');
  await page.fill('#in-final_volume', '50 mL');
  await expect(result).toContainText('nothing to calculate');
  await expect(result).toHaveClass(/error/);
});

test('dilution-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [stock, target, volume, text] of [
    ['5 M', '1:10', '110 mL', 'Stock volume: 11 mL'],
    ['5 M', '1:10', '110 mL', '1:10 was read as 1 part of stock in 10 parts in total'],
    ['5 M', '1+10', '110 mL', 'Stock volume: 10 mL'],
    ['5 M', '1:1', '100 mL', 'For equal parts write 1+1'],
    ['5 M', '1 M', '1,500 mL', 'could be 1500 or 1.500'],
    ['5 M', '1 M', '12,5 mL', '12,5 was read as 12.5'],
    ['5 M', '1 M', '+90 mL', 'stock plus solvent'],
    ['5 M', '1 M', '100 ML', 'If you mean mL, write mL'],
    ['5 M', '1 M', '1 gallon', 'different sizes'],
    ['5 m', '1 M', '100 mL', 'molality'],
    ['5 M', '0.1', '100 mL', 'such as 1/10'],
    ['37% w/w', '1%', '100 mL', 'density'],
    ['5%', '10 mg/mL', '100 mL', '5% was read as grams per 100 mL (w/v)'],
    ['5', '1', '100', 'same unit as the one that was entered'],
    ['1 M', '2 M', '100 mL', 'higher than the stock'],
    ['1 M', '1 mg/mL', '100 mL', 'molar mass'],
    ['5 M', '1 M', 'é', 'is not a number with a unit'],
    ['5 M', '1 M', '9'.repeat(101), 'at most 100 characters'],
  ]) {
    await page.fill('#in-stock_concentration', stock);
    await page.fill('#in-final_concentration', target);
    await page.fill('#in-final_volume', volume);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

// In capitals, mM would read MM, which the tool refuses.
test('dilution-calc: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  for (const name of ['stock_concentration', 'stock_volume', 'final_concentration', 'final_volume']) {
    await expect(page.locator(`label[for="in-${name}"]`)).toHaveCSS('text-transform', 'none');
  }
});
