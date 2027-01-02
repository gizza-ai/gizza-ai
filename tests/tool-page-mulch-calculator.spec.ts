import { test, expect } from './fixtures';

const url = '/tools/mulch-calculator/';
const out = '#tool-output';

// By hand: 200 sq ft × 0.25 ft = 50 cu ft; ÷ 27 = 1.85 cu yd; ÷ 2 = 25 bags × $4.50 = $112.50.
test('mulch-calculator: volume, bags and cost', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-bed', '10 ft x 20 ft');
  await page.fill('#in-depth', '3 in');
  await page.fill('#in-price', '$4.50 per bag');
  await expect(page.locator('#tool-output .mulch-answer')).toHaveText('1.85 cu yd, or 25 bags of 2 cu ft', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Cost: $112.50 for 25 bags');
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(0, 11)).toEqual([
    '1.85 cu yd, or 25 bags of 2 cu ft',
    'Cost: $112.50 for 25 bags',
    '',
    'Volume: 50 cu ft = 1.85 cu yd = 1.42 m³ = 1,415.84 L',
    'Area: 200 sq ft (18.58 m²)',
    'Depth: 3 in (7.62 cm)',
    'Bags: 50 ÷ 2 cu ft = 25',
    'At this depth, 1 cu yd covers 108 sq ft and 1 m³ covers 13.12 m²',
    '',
    'Read as',
    '- Bed: 10 ft × 20 ft = 200 sq ft',
  ]);
});

// 4 × 12 = 48 sq ft; π × 3² = 28.27; triangle 6 × 8 ÷ 2 = 24. Together 100.27 × 0.25 = 25.07 cu ft, 12.53 bags.
test('mulch-calculator: three shapes, one per line', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-bed', "4' x 12'\ncircle 6 ft diameter\ntriangle 6 ft x 8 ft");
  await page.fill('#in-depth', '3"');
  await expect(page.locator(out)).toContainText('0.93 cu yd, or 13 bags of 2 cu ft', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Bed 2: circle, 6 ft diameter = 28.27 sq ft');
  await expect(page.locator(out)).toContainText('Bags: about 25.07 ÷ 2 cu ft = 12.53, rounded up to 13');
});

// 10 m² × 0.075 m = 0.75 m³ = 750 L = 15 bags of 50 L; × 1600 = 1200 kg.
test('mulch-calculator: metric link with a density', async ({ page }) => {
  await page.goto(`${url}?bed=5%20m%20x%202%20m&depth=7.5%20cm&bag_size=50%20L&density=1600%20kg%2Fm3`);
  await expect(page.locator(out)).toContainText('0.75 m³, or 15 bags of 50 L', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Weight: 1,200 kg (2,645.55 lb)');
});

test('mulch-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-depth', '3');
  await page.fill('#in-bed', '10x20');
  await expect(body).toContainText('Beds: "10x20" has no unit. It could be feet or meters, so add ft or m.', { timeout: 15000 });
  await page.fill('#in-bed', 'circle 6 ft');
  await expect(body).toContainText('could mean the diameter or the radius');
  await page.fill('#in-bed', '1,500 sq ft');
  await expect(body).toContainText('Depth: "3" has no unit. It could be inches or centimeters, so add in or cm.');
  await page.fill('#in-depth', '3 in');
  await expect(page.locator(out)).toContainText('1,500 was read as 1500, with a thousands comma.');
});
