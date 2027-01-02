import { test, expect } from './fixtures';

const url = '/tools/paint-calculator/';
const out = '#tool-output';

// thisoldhouse.com: 20 x 10 ft, 8 ft high, less 60 sq ft of doors and windows is 420 sq ft; two coats at 400 sq ft
// per gallon are 2.1 gallons: 3 gallons, or 2 gallons and a quart.
test('paint-calculator: exact result for a room', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-surface')).toHaveValue('room');
  await expect(result).toHaveText('');
  await page.fill('#in-size', '20 ft x 10 ft x 8 ft');
  await page.fill('#in-doors', '2 x 20 sq ft');
  await page.fill('#in-windows', '2 x 10 sq ft');
  await page.fill('#in-coverage', '400 sq ft/gal');
  await expect(result).toContainText('Paint: 2.10 US gal', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Paint: 2.10 US gal (7.95 L) for 2 coats\nBuy: 3 cans of 1 US gal\nOr: 9 × 1 US qt, or 1 × 5 US gal\nLeast left over: 2 × 1 US gal + 1 × 1 US qt\n\n- Room: 20 ft long × 10 ft wide × 8 ft high\n- Walls: 480 sq ft (44.6 m²)\n- Doors: minus 40 sq ft, for 2 × 20 sq ft\n- Windows: minus 20 sq ft, for 2 × 10 sq ft\n- To paint: 420 sq ft (39 m²), each coat\n- Coverage: 400 sq ft per US gal (9.82 m² per L) per coat',
  );
});

// resene.co.nz: 4 walls of 3.5 x 3 m are 42 m2; two coats at 11 m2 per litre are 7.6 litres, so 8.
test('paint-calculator: metric deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ surface: 'walls', size: '4 x 3.5 m x 3 m', coverage: '11 m2/L', can_size: '1 L' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Paint: 7.64 L (2.02 US gal) for 2 coats\nBuy: 8 cans of 1 L', { timeout: 15000 });
  await expect(result).toContainText('Walls: 42 m²');
  await expect(result).toContainText('was read as 4 equal walls of 3.5 m × 3 m');
});

// almanac.com: 10 x 15 x 8 ft with 2 doors and 2 windows leaves 328 sq ft; the ceiling has 150.
test('paint-calculator: every ceiling choice', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ surface: 'room', size: '10 ft x 15 ft x 8 ft', doors: '2', windows: '2', coats: '1', coverage: '400 sq ft/gal' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('To paint: 328 sq ft', { timeout: 15000 });
  await expect(result).toContainText('for 1 coat\nBuy: 1 can of 1 US gal');
  await expect(result).not.toContainText('Ceiling');
  await page.selectOption('#in-ceiling', 'same_paint');
  await expect(result).toContainText('To paint: 478 sq ft');
  await expect(result).toContainText('Buy: 2 cans of 1 US gal');
  await page.selectOption('#in-ceiling', 'separate_paint');
  await expect(result).toContainText('Paint for the ceiling: 0.38 US gal (1.42 L) for 1 coat\nBuy: 1 can of 1 US gal\nOr: 2 × 1 US qt');
  await expect(result).toContainText('Paint for the walls: 0.82 US gal');
});

test('paint-calculator: the size field explains itself', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const label = page.locator('label[for="in-size"]');
  for (const [surface, text, area] of [['room', 'Length x width x height', '432 sq ft'], ['walls', 'Length x height of each wall', '176 sq ft']]) {
    await page.fill('#in-size', '');
    await page.selectOption('#in-surface', surface);
    await expect(label).toContainText(text);
    // The placeholder must be a size that works.
    await page.fill('#in-size', (await page.getAttribute('#in-size', 'placeholder'))!);
    await expect(result).toContainText(`Walls: ${area}`, { timeout: 15000 });
  }
});

test('paint-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ surface: 'room', size: '12 ft x 15 ft x 8 ft' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Walls: 432 sq ft', { timeout: 15000 });
  for (const [field, value, message] of [
    ['size', '12 x 15 x 8', 'Size: "12 x 15 x 8" has no unit, so it could be feet, inches or meters'],
    ['size', '12 x 15 x 8 ft', 'were read as ft too'],
    ['size', '12 ft x 15 ft', 'The height of the walls is missing. For single walls, choose "Single walls" at the top'],
    ['size', '180 sq ft', 'cannot be worked out from its floor area'],
    ['size', "12' x 15' x 8'6\"", 'Walls: 459 sq ft'],
    ['size', '12 ft x 15 ft x 8.6 ft', '8.6 ft (8 ft 7.2 in) is not 8 feet 6 inches'],
    ['size', '1,500 mm x 4 m x 2 m', 'could be 1500 or 1.500'],
    ['size', "12' x 15' x 8\"", 'too small for a room'],
    ['doors', '3 ft x 70 ft', 'Doors: one of 210 sq ft is larger than the largest wall of 120 sq ft'],
    ['doors', '3 x 7', 'Doors: "3 x 7" has no unit'],
    ['windows', '40', 'Doors and windows: together they are 600 sq ft'],
    ['coverage', '350-400 sq ft/gal', 'Coverage: "350-400 sq ft/gal" is a range'],
    ['coverage', '100', 'Coverage: "100" has no unit'],
    ['coverage', '400', 'was read as 400 sq ft per US gal'],
    ['coverage', '400 sq ft/imperial gal', '400 sq ft per imperial gal (8.17 m² per L)'],
    ['can_size', '5', 'Can size: "5" has no unit, so it could be gallons or liters'],
    ['can_size', '5 gal', 'Buy: 1 can of 5 US gal'],
    ['coats', '11', 'Coats must be a whole number from 1 to 10'],
    ['coats', '10', 'for 10 coats'],
    ['coats', '1,000', 'Coats must be a whole number'],
    ['extra_percent', '0.1', 'Extra: 0.1 could be 0.1% or 10%'],
    ['extra_percent', '51', 'Extra must be a number from 0 to 50'],
    ['extra_percent', '50', 'with 50% extra'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).not.toContainText('_');
    await input.fill(before);
    await expect(result).toContainText('Walls: 432 sq ft');
  }
});

// The page prints a link as an example; it must work as it is.
test('paint-calculator: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/paint-calculator/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  // (432 - 21 - 24) x 2 / 350 = 2.211
  await expect(page.locator(out)).toContainText('Paint: 2.22 US gal (8.38 L) for 2 coats\nBuy: 3 cans of 1 US gal', { timeout: 15000 });
});

test('paint-calculator: example chips and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['12 × 15 ft room', 'Paint: 2.18 US gal (8.25 L) for 2 coats\nBuy: 3 cans of 1 US gal'],
    // 45 - 1.6 - 1.68 = 41.72 m2 and 20 m2, x 2 / 12
    ['4 × 5 m room with ceiling', 'Paint for the walls: 6.96 L (1.84 US gal) for 2 coats\nBuy: 3 cans of 2.5 L'],
    ['One accent wall', 'Paint: 0.75 US gal (2.84 L) for 2 coats, with 10% extra\nBuy: 3 cans of 1 US qt'],
    ['800 sq ft of new drywall, primer', 'Paint: 3.20 US gal (12.12 L) for 1 coat\nBuy: 4 cans of 1 US gal'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
  await expect(page.locator('#in-coats')).toHaveValue('2');
});
