import { test, expect, fillLarge } from './fixtures';

const url = '/tools/baking-pan-convert/';
const out = '#tool-output';

// Python: pi * 8**2 / 4 = 50.265, pi * 10**2 / 4 = 78.540, ratio 1.5625.
test('baking-pan-convert: exact text by area', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-from', '8 in round');
  await page.fill('#in-to', '10 in round');
  const result = page.locator(out);
  await expect(result).toContainText('1.5625', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Multiply by 1.5625',
      'About 1 1/2, which is 4% less.',
      '',
      'Recipe pan: 8 in round (diameter)',
      '  Area: 50.27 sq in (324.3 cm²)',
      'Your pan: 10 in round (diameter)',
      '  Area: 78.54 sq in (506.7 cm²)',
      'Factor by area: 78.54 ÷ 50.27 sq in = 1.5625',
      '',
      'Notes:',
      '- Scaled by area, so the batter is as deep as before. Check that your pan is deep enough.',
      '- The baking time is not calculated. Start checking early, as it can change with the pan.',
    ].join('\n'),
  );
});

// (23 / 20)**2 = 1.3225; 200 g = 264.5, 1/2 tsp = 0.661, 3 eggs = 3.97
test('baking-pan-convert: deep link with a list', async ({ page }) => {
  const list = '200 g flour\n1/2 tsp salt\n\n3 eggs\npinch of nutmeg';
  await page.goto(`${url}?from=${encodeURIComponent('20 cm round')}&to=${encodeURIComponent('23 cm round')}&amounts=${encodeURIComponent(list)}`);
  const result = page.locator(out);
  await expect(result).toContainText('Amounts × 1.3225:', { timeout: 15000 });
  expect(await result.textContent()).toContain(
    'Amounts × 1.3225:\n265 g flour\n0.661 tsp (about 2/3) salt\n\n3.97 eggs\npinch of nutmeg  [not scaled: no number at the start]\n',
  );
  await expect(result).toContainText('Eggs are not rounded');
  await expect(page.locator('#in-amounts')).toHaveValue(list);
});

test('baking-pan-convert: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['9x13 in to two 9 in rounds', '2 × 63.62 = 127.23 sq in'],
    ['20 cm to 23 cm round, with a list', '198 g sugar'],
    ['With depths', 'Factor by volume (used): 192 ÷ 127.2 cu in = 1.509'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('baking-pan-convert: a size that can be cm or inches is asked about', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-from', '20 round');
  await page.fill('#in-to', '9 in round');
  await expect(page.locator(out)).toContainText('Recipe pan: is 20 in cm or inches? Write the unit after the number: 20 cm or 20 in.', { timeout: 15000 });
  await page.fill('#in-from', '20 cm round');
  // (22.86 / 20)**2 = 1.30645 (Python)
  await expect(page.locator(out)).toContainText('Multiply by 1.3064', { timeout: 15000 });
});

test('baking-pan-convert: the longest list', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-from', '9x13 in');
  await page.fill('#in-to', '8x8 in');
  await fillLarge(page, '#in-amounts', Array(200).fill('100 g flour').join('\n'));
  await expect(page.locator(out)).toContainText('54.7 g flour', { timeout: 15000 });
  expect((await page.locator(out).textContent())!.match(/54\.7 g flour/g)).toHaveLength(200);
});
