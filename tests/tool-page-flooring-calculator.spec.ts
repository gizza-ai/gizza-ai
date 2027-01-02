import { test, expect } from './fixtures';

const url = '/tools/flooring-calculator/';
const out = '#tool-output';

// By hand: 12 × 15 = 180 sq ft, × 1.10 = 198, ÷ 2 = 99 tiles, ÷ 16 = 12.38, so 13 boxes at $45 = $585.
test('flooring-calculator: tiles, boxes and cost', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-room', '12 ft x 15 ft');
  await page.fill('#in-tile_size', '12 x 24 in');
  await page.fill('#in-pieces_per_box', '8');
  await page.fill('#in-price', '$45 per box');
  await expect(page.locator('#tool-output .flooring-answer')).toHaveText('Buy 13 boxes (104 pieces)', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Cost: $585.00 for 13 boxes');
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(0, 13)).toEqual([
    'Buy 13 boxes (104 pieces)',
    'Cost: $585.00 for 13 boxes',
    '',
    'Floor: 180 sq ft (16.72 m²)',
    'With 10% waste: 198 sq ft (18.39 m²)',
    'Pieces: 198 ÷ 2 sq ft = 99 (90 without waste)',
    'Boxes: 198 ÷ 16 sq ft = 12.38, rounded up to 13',
    'Full boxes cover 208 sq ft, which is 28 sq ft more than the floor',
    '',
    'Read as',
    '- Room: 12 ft × 15 ft',
    '- Tile or plank: 12 in × 24 in, 2 sq ft (0.19 m²) each',
    '- Box: 8 pieces',
  ]);
});

// 12 × 15 + 4 × 6 − 3 × 6 = 186 sq ft; × 1.15 = 213.9; ÷ 22.5 = 9.51.
test('flooring-calculator: L-shape by line, a cut-out and the label of a box', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-room', "12' x 15'\n4 ft x 6 ft");
  await page.fill('#in-minus', '3 ft x 6 ft');
  await page.fill('#in-waste_percent', '15%');
  await page.fill('#in-box_coverage', '22.5 sq ft');
  await expect(page.locator(out)).toContainText('Buy 10 boxes', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Room: 204 sq ft, minus 18 sq ft');
  await expect(page.locator(out)).toContainText('With 15% waste: 213.9 sq ft');
});

// 4 × 3.5 = 14 m²; × 1.1 ÷ 0.36 = 42.78, so 43 tiles and 11 boxes of 4.
test('flooring-calculator: metric link', async ({ page }) => {
  await page.goto(`${url}?room=4%20m%20x%203.5%20m&tile_size=60%20x%2060%20cm&pieces_per_box=4`);
  await expect(page.locator(out)).toContainText('Buy 11 boxes (44 pieces)', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Pieces: 15.4 ÷ 0.36 m² = 42.78, rounded up to 43 (39 without waste)');
});

test('flooring-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-room', '12 x 15');
  await expect(body).toContainText('Room: "12 x 15" has no unit. It could be feet or meters, so add ft or m.', { timeout: 15000 });
  await page.fill('#in-room', '12 ft x 15 ft');
  await page.fill('#in-tile_size', '60x60');
  await expect(body).toContainText('Tile or plank size: "60x60" has no unit. Tile sizes are in inches in the US');
  await page.fill('#in-tile_size', '12 x 24 in');
  await page.fill('#in-pieces_per_box', '8');
  await page.fill('#in-box_coverage', '22.5 sq ft');
  await expect(body).toContainText('Area per box: 8 pieces of this tile size cover 16 sq ft, but the area per box is 22.5 sq ft.');
  await page.fill('#in-box_coverage', '');
  await page.fill('#in-tile_size', '');
  await page.fill('#in-pieces_per_box', '');
  await page.fill('#in-room', '1,500 sq ft');
  await expect(page.locator(out)).toContainText('1,500 was read as 1500, with a thousands comma.');
});
