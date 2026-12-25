import { test, expect, fillLarge } from './fixtures';

const url = '/tools/cooking-convert/';
const out = '#tool-output';
const wait = { timeout: 15000 };

// 125 g per US cup: USDA SR Legacy (April 2018), food 168894.
test('cooking-convert: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-input', '2 1/4 cups all-purpose flour');
  await expect(result).toContainText('281 g', wait);
  expect(await result.textContent()).toBe(
    [
      '2 1/4 cups all-purpose flour = 281 g',
      '',
      'Weight used: 125 g per US cup (0.528 g per ml)',
      'Source: USDA SR Legacy, food 168894: Wheat flour, white, all-purpose, enriched, bleached, 1 cup = 125 g',
      'Measures: US (cup 236.6 ml, tablespoon 14.8 ml, teaspoon 4.9 ml, fl oz 29.6 ml)',
    ].join('\n'),
  );
  await expect(page.getByRole('link', { name: 'Download' })).toBeVisible();
});

// 1 cup of water weighs 237 g (USDA) and measures 236.588 ml (NIST Handbook 44).
test('cooking-convert: deep link and every option', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ input: '1 cup water', to: 'oz', measures: 'metric' })}`);
  const result = page.locator(out);
  // 250 ml x 237 / 236.588 = 250.4 g = 8.83 oz
  await expect(result).toContainText('1 cup water = 8.83 oz', wait);
  await page.selectOption('#in-measures', 'us');
  for (const [to, text] of [
    ['auto', '237 g'],
    ['g', '237 g'],
    ['kg', '0.237 kg'],
    ['oz', '8.36 oz'],
    ['lb', '0.522 lb'],
    ['ml', '236.588 ml'],
    ['l', '0.2366 l'],
    ['cup', '1 cup'],
    ['tbsp', '16 tbsp'],
    ['tsp', '48 tsp'],
    ['fl-oz', '8 fl oz'],
  ]) {
    await page.selectOption('#in-to', to);
    await expect(result).toContainText(`1 cup water = ${text}`);
  }
  await page.fill('#in-input', '1 tbsp');
  await page.selectOption('#in-to', 'ml');
  for (const [measures, text] of [
    ['metric', '15 ml'],
    ['australia', '20 ml'],
    ['uk', '15 ml'],
    ['us', '14.787 ml'],
  ]) {
    await page.selectOption('#in-measures', measures);
    await expect(result).toContainText(`1 tbsp = ${text}`);
  }
  await page.selectOption('#in-measures', 'uk');
  await page.fill('#in-input', '1 pint');
  await expect(result).toContainText('568.261 ml');
});

test('cooking-convert: own weight per cup', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-input', '2 cups caster sugar');
  await expect(result).toContainText('fill in "Your own weight per cup" with the weight of one cup', wait);
  await page.fill('#in-grams_per_cup', '190');
  await expect(result).toContainText('2 cups caster sugar = 380 g');
  for (const bad of ['0', '-5', '1001']) {
    await page.fill('#in-grams_per_cup', bad);
    await expect(result).toContainText('"Your own weight per cup" must be from 1 to 1000');
    await expect(result).toHaveClass(/error/);
  }
});

test('cooking-convert: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['1,500 g flour', 'could be 1500 or 1.500'],
    ['11/2 cups flour', 'could be 1 1/2 without the space or 5.5'],
    ['1-2 cups flour', 'is a range'],
    ['1 cup cornflour', 'cornstarch in the UK and ground corn in the US'],
    ['1 cup rice', 'long-grain white rice (raw)'],
    ['1 cup powdered sugar, sifted', 'before or after sifting'],
    ['2 eggs', 'has no unit'],
    ['-1 cup flour', 'greater than 0'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(message, wait);
    await expect(result).toHaveClass(/error/);
  }
  for (const [input, note] of [
    ['1½ cups flour', '"flour" was read as all-purpose flour'],
    ['8 oz milk', 'oz was read as weight'],
    ['1 T honey', '"T" was read as tablespoon'],
    ['1 cup walnuts, chopped', 'measured in that state'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(note, wait);
    await expect(result).not.toHaveClass(/error/);
  }
});

test('cooking-convert: recipe, examples and limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: 'Cookie recipe' }).click();
  await expect(result).toContainText('8 amounts converted', wait);
  const table = page.locator('.amounts-table');
  // USDA: butter 227, granulated sugar 200, packed brown sugar 220, chocolate chips 168 g per cup.
  for (const row of [/butter, softened +227 g/, /granulated sugar +150 g/, /brown sugar +165 g/, /chips +336 g/]) {
    await expect(table).toContainText(row);
  }
  await page.getByRole('button', { name: 'Grams to US cups' }).click();
  await expect(table).toContainText(/250 g all-purpose flour +2 cups/);
  await page.getByRole('button', { name: 'Metric cup of rice' }).click();
  // 185 g x 250 / 236.588
  await expect(result).toContainText('= 195 g');
  await page.getByRole('button', { name: 'Own weight: kosher salt' }).click();
  // 135 g x 2 / 48
  await expect(result).toContainText('= 5.63 g');
  await page.fill('#in-grams_per_cup', '');
  await page.fill('#in-input', '1 cup sugar\n2 eggs');
  await expect(result).toContainText('1 of 2 amounts converted; 1 not converted.');
  await expect(result).toContainText('- "2 eggs" has no unit');
  await fillLarge(page, '#in-input', '1 cup butter\n'.repeat(200));
  await expect(result).toContainText('200 amounts converted');
  await fillLarge(page, '#in-input', '1 cup butter\n'.repeat(201));
  await expect(result).toContainText('at most 200');
  await fillLarge(page, '#in-input', 'a'.repeat(10001));
  await expect(result).toContainText('at most 10000 characters');
});
