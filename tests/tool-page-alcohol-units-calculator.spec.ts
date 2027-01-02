import { test, expect, fillLarge } from './fixtures';

const url = '/tools/alcohol-units-calculator/';
const out = '#tool-output';
const limits = 'Not worked out here: blood alcohol, whether someone is fit to drive, and what amount is safe.';

// 2.95 units: the worked example of the NHS page "Calculating alcohol units". The other values: Python fractions.
test('alcohol-units-calculator: exact text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-drinks', 'UK pint at 5.2%');
  const result = page.locator(out);
  await expect(result.locator('.units-answer')).toHaveCount(1, { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'UK pint (568 ml) at 5.2%',
      '2.95 UK units, 1.66 US standard drinks, 2.33 Australian standard drinks',
      '29.54 ml = 23.30 g of pure alcohol, 163 kcal from the alcohol',
      '',
      limits,
    ].join('\n'),
  );
});

test('alcohol-units-calculator: a list with a total', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-drinks', '2 UK pints of 4%\nGin: 25 ml at 40%');
  const result = page.locator(out);
  await expect(result.locator('.units-table')).toHaveCount(1, { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Total of 3 drinks',
      '5.54 UK units, 3.12 US standard drinks, 4.37 Australian standard drinks',
      '55.44 ml = 43.74 g of pure alcohol, 306 kcal from the alcohol',
      '',
      'Drink                       Alcohol ml  Grams  UK units  US drinks  AU drinks  kcal',
      '2 × UK pint (568 ml) at 4%       45.44  35.85      4.54       2.56       3.59   251',
      '  each                           22.72  17.93      2.27       1.28       1.79   125',
      'Gin: 25 ml at 40%                10.00   7.89      1.00       0.56       0.79    55',
      'Total                            55.44  43.74      5.54       3.12       4.37   306',
      '',
      limits,
    ].join('\n'),
  );
});

test('alcohol-units-calculator: a pint without a country, then with one', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-drinks', '2 pints of 4%');
  const result = page.locator(out);
  await expect(result).toContainText('There are two results', { timeout: 15000 });
  await expect(result.locator('.units-answer strong').nth(0)).toContainText('4.54 UK units');
  await expect(result.locator('.units-answer strong').nth(1)).toContainText('3.78 UK units');
  await page.selectOption('#in-country', 'us');
  await expect(result).not.toContainText('There are two results');
  await expect(result).toContainText('2 × US pint (473 ml) at 4%');
});

test('alcohol-units-calculator: deep link with both parameters', async ({ page }) => {
  await page.goto(`${url}?drinks=${encodeURIComponent('12 fl oz at 5%; shot, 80 proof')}&country=us`);
  const result = page.locator(out);
  await expect(result).toContainText('2.00 US standard drinks', { timeout: 15000 });
  await expect(result).toContainText('US shot (44.36 ml) at 40% (80 proof)');
  await expect(page.locator('#in-country')).toHaveValue('us');
});

test('alcohol-units-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['UK pint at 5.2%', '2.95 UK units, 1.66 US standard drinks'],
    ['12 fl oz beer and a US shot', '3.55 UK units, 2.00 US standard drinks'],
    ['A list for the evening', '6.80 UK units'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('alcohol-units-calculator: an error names the drink and can be corrected', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-drinks', '330 ml at 5%\na glass of wine, 13%');
  const result = page.locator(out);
  await expect(result).toContainText('Drink 2 ("a glass of wine, 13%"): The size of the drink is missing', { timeout: 15000 });
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-drinks', '330 ml at 5%\na large glass of wine, 13%');
  await expect(result).toContainText('4.90 UK units');
  await expect(result).not.toHaveClass(/error/);
});

test('alcohol-units-calculator: names are shown as text', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-drinks', '<b>Café</b> & Co: 25 ml at 40%');
  await expect(page.locator(out)).toContainText('<b>Café</b> & Co: 25 ml at 40%', { timeout: 15000 });
});

test('alcohol-units-calculator: too long a list is refused', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-drinks', '330 ml at 5%\n'.repeat(5000));
  await expect(page.locator(out)).toContainText('longer than 5000 characters', { timeout: 15000 });
});

test('alcohol-units-calculator: a large bottle of wine is not a glass, in any order', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [drink, word] of [['white wine small bottle 12%', 'small'], ['wine bottle large 13%', 'large']]) {
    await page.fill('#in-drinks', drink);
    await expect(result).toContainText(`"${word}" together with "bottle" has no fixed size`, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
  }
  // 750 ml x 12% = 90 ml: 9 units.
  await page.fill('#in-drinks', 'white wine bottle 12%');
  await expect(result).toContainText('9.00 UK units');
});

// NHS: 25 ml at 40% is 1 unit. 330 x 5 / 1000 = 1.65.
test('alcohol-units-calculator: a pasted table with a title, a decimal comma and a name with a number', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-drinks', 'My drinks tonight:\n| Drink | Size | ABV |\n|---|---|---|\n| Beer | 330 ml | 5% |\n| Gin | 2,5 cl | 40% |');
  const result = page.locator(out);
  await expect(result).toContainText('Total of 2 drinks\n2.65 UK units', { timeout: 15000 });
  await expect(result).toContainText('"2,5" was read as 2.5');
  await page.fill('#in-drinks', 'Heineken 0.0: 330 ml at 0%');
  await expect(result).toContainText('Heineken 0.0: 330 ml at 0%\n0.00 UK units');
});

test('alcohol-units-calculator: two drinks on one line get the right advice', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-drinks', '4 pints @ 4.5%, 2 x 25ml @ 40%');
  const result = page.locator(out);
  await expect(result).toContainText('A second drink begins at "2 x". Write each drink on its own line, or put a semicolon between them.', { timeout: 15000 });
});
