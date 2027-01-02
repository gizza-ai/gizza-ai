import { test, expect, fillLarge } from './fixtures';

const url = '/tools/bakers-percentage/';
const out = '#tool-output';

// 700 / 1000, 20 / 1000, 200 / 1000, and (700 + 100) / (1000 + 100) = 72.7%.
test('bakers-percentage: exact text for a sourdough recipe', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-recipe', 'flour 1000 g\nwater 700 g\nsalt 20 g\nstarter 200 g');
  const result = page.locator(out);
  await expect(result).toContainText('72.7%', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      "Ingredient  Baker's %  Weight",
      'flour            100%  1000 g',
      'water             70%   700 g',
      'salt               2%    20 g',
      'starter           20%   200 g',
      'Dough            192%  1920 g',
      '',
      'True hydration, with the starter: 72.7% (800 g water ÷ 1100 g flour)',
      'Added water ÷ added flour: 70%',
      'In the starter (100% hydration): 100 g flour + 100 g water',
      '',
      'The starter is counted on top of the flour (100% is the flour you add).',
      'Counted inside the totals (100% is all flour, and the water % is all water, both with the starter): flour 100%, water 72.7%, salt 1.82%, starter 18.2%; true hydration 72.7%.',
    ].join('\n'),
  );
});

// 1800 / 1.72 = 1046.5 g of flour in total, of which 104.65 g is in the 209.3 g of starter.
test('bakers-percentage: deep link with the starter included', async ({ page }) => {
  const recipe = encodeURIComponent('flour 100%, water 70%, salt 2%, starter 20%');
  await page.goto(`${url}?recipe=${recipe}&make=1800%20g&starter_hydration=100&starter_method=included`);
  const result = page.locator(out);
  await expect(result).toContainText('For 1800 g of dough', { timeout: 15000 });
  const lines = (await result.textContent())!.split('\n');
  expect(lines.slice(3, 8)).toEqual([
    'flour            100%   942 g',
    'water             70%   628 g',
    'salt               2%    21 g',
    'starter           20%   209 g',
    'Dough            172%  1800 g',
  ]);
  await expect(result).toContainText('True hydration, with the starter: 70% (733 g water ÷ 1047 g flour)');
  await page.selectOption('#in-starter_method', 'on-top');
  await expect(result).toContainText('True hydration, with the starter: 72.7%');
});

// 1500 / 1.66 = 903.6 g of flour.
test('bakers-percentage: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [name, text] of [
    ['Sourdough recipe to percentages', 'Dough            192%  1920 g'],
    ['6 pizza balls of 250 g', '00 flour         100%   904 g'],
    ['1800 g sourdough at 70% overall', 'flour            100%   942 g'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect.poll(async () => await result.textContent(), { timeout: 15000 }).toContain(text);
  }
});

test('bakers-percentage: cups, 0.7 and a recipe without flour are refused', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-recipe', '2 cups flour');
  await expect(result).toContainText('cooking-convert', { timeout: 15000 });
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-recipe', 'flour 100%\nwater 0.7%');
  await expect(result).toContainText('Write percentages as 70%, not as 0.7.');
  await page.fill('#in-recipe', 'water 300 g');
  await expect(result).toContainText('There is no flour in the recipe');
  await page.fill('#in-recipe', 'flour 500 g\nwater 350 g');
  await expect(result).toContainText('Hydration: 70%');
  await expect(result).not.toHaveClass(/error/);
});

test('bakers-percentage: a stiff starter needs its hydration', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-recipe', 'flour 400 g\nwater 300 g\nbiga 150 g');
  const result = page.locator(out);
  await expect(result).toContainText('The hydration of "biga" is needed', { timeout: 15000 });
  await page.fill('#in-starter_hydration', '50');
  // 100 g flour and 50 g water: 350 / 500.
  await expect(result).toContainText('True hydration, with the starter: 70% (350 g water ÷ 500 g flour)');
});

// King Arthur Baking, "Hydration in bread dough, explained": 425 g water / 550 g flour = 77%.
test('bakers-percentage: the hydration of a starter next to its amount', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const base = 'all-purpose flour 400 g\nwhole wheat flour 50 g\nrye flour 50 g\nwater 375 g\nsalt 11 g\n';
  await page.fill('#in-recipe', `${base}starter 100 g hydration 100%`);
  await expect(result).toContainText('True hydration, with the starter: 77.3% (425 g water ÷ 550 g flour)', { timeout: 15000 });
  await page.fill('#in-recipe', 'flour 100%\nwater 70%\nstarter 30% hydration 100%');
  await expect(result).toContainText('either percentage can be the hydration');
  await expect(result).toHaveClass(/error/);
});

// 1500 / 1.92 = 781.25 g of flour.
test('bakers-percentage: the example link on the page works', async ({ page }) => {
  const recipe = encodeURIComponent('flour 1000 g\nwater 700 g\nsalt 20 g\nstarter 200 g');
  await page.goto(`${url}?recipe=${recipe}&make=6%20x%20250%20g&starter_hydration=100&starter_method=on-top`);
  await expect(page.locator(out)).toContainText('For 6 pieces of 250 g (recipe × 0.7813)', { timeout: 15000 });
  await expect(page.locator('#tool-output .dough-table')).toContainText('781 g');
});

test('bakers-percentage: too long a recipe is refused', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-recipe', 'flour 1 g\n'.repeat(10000));
  await expect(page.locator(out)).toContainText('longer than 5000 characters', { timeout: 15000 });
});

// (450 + 50) g of flour: 350 / 500 = 70%, 450 / 500 = 90%.
test('bakers-percentage: a name that is not known needs a mark', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-recipe', 'strong white 450 g\nrye 50 g\nwater 350 g\nsalt 10 g');
  await expect(result).toContainText('does not know the name "strong white"', { timeout: 15000 });
  await expect(result).toContainText('strong white (flour)');
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-recipe', 'strong white (flour) 450 g\nrye 50 g\nwater 350 g\nsalt 10 g');
  await expect(result).toContainText('Hydration: 70%');
  expect(await result.textContent()).toContain('strong white        90%   450 g');
  // 350 / 50
  await page.fill('#in-recipe', 'strong white (other) 450 g\nrye 50 g\nwater 350 g');
  await expect(result).toContainText('A hydration of 700% is unusual');
  await expect(result).toContainText('Counted as flour: rye. Counted as water: water.');
});
