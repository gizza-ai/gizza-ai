import { test, expect } from './fixtures';

const url = '/tools/concrete-calculator/';
const out = '#tool-output';

// concretenetwork.com: 10 x 10 ft, 4 in thick, with 10% extra is 1.36 cu yd, 62 bags of 80 lb and a ready-mix order of 1.50 cu yd.
test('concrete-calculator: exact result for a slab', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-shape')).toHaveValue('slab');
  await expect(result).toHaveText('');
  await page.fill('#in-size', '10 ft x 10 ft x 4 in');
  await expect(result).toContainText('Bags: 62 bags of 80 lb', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Concrete: 1.36 cu yd (1.04 m³), with 10% extra for waste\nBags: 62 bags of 80 lb, at about 0.6 cu ft per bag\n\n- Slab: 10 ft long × 10 ft wide × 4 in thick\n- Without extra: 1.23 cu yd = 33.33 cu ft = 0.944 m³\n- Ready-mix order: 1.5 cu yd, rounded up to a quarter\n- Or in other bags: 82 × 60 lb, 98 × 50 lb, 123 × 40 lb, 55 × 90 lb\n- Weight of the concrete: about 5,000 lb\n\nNotes\n- For more than about 1 cubic yard (0.76 m³), delivered ready-mix is usually less work than bags.',
  );
});

// calculate.co.nz: 3 x 3 x 0.1 m with 10% is 0.99 m3, 110 bags of 20 kg or 55 of 40 kg.
test('concrete-calculator: metric deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ shape: 'slab', size: '3 m x 3 m x 100 mm' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Concrete: 0.990 m³', { timeout: 15000 });
  await expect(result).toContainText('Bags: 110 bags of 20 kg');
  await expect(result).toContainText('55 × 40 kg');
  await page.fill('#in-bag_yield', '0.01 m3');
  await expect(result).toContainText('Bags: 99 bags, at 0.01 m³ per bag');
});

test('concrete-calculator: every shape names its measurements', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const label = page.locator('label[for="in-size"]');
  await page.fill('#in-waste_percent', '0');
  for (const [shape, text, size, volume] of [
    ['slab', 'Length x width x thickness', '81 sq ft x 4 in', '1.00 cu yd'],
    ['footing', 'Length x width x depth', "27' x 12\" x 1'", '1.00 cu yd'],
    ['column', 'Side x side x height', '3 ft x 3 ft x 3 ft', '1.00 cu yd'],
    // 3.1416 cu ft / 27 and 26.18 cu ft / 27
    ['round_column', 'Diameter x height', '12 in x 4 ft', '0.116 cu yd'],
    ['round_slab', 'Diameter x thickness', '10 ft x 4 in', '0.970 cu yd'],
  ]) {
    await page.fill('#in-size', '');
    await page.selectOption('#in-shape', shape);
    await expect(label).toContainText(text);
    // The placeholder must be a size that works.
    await page.fill('#in-size', (await page.getAttribute('#in-size', 'placeholder'))!);
    await expect(result).toContainText('Concrete: ', { timeout: 15000 });
    await page.fill('#in-size', size);
    await expect(result).toContainText(`Concrete: ${volume}`);
  }
});

// Bags per 27 cu ft (inchcalculator.com: 45, 60 and 72 for 80, 60 and 50 lb); metric: 1 m3 at the yields on the page.
test('concrete-calculator: every bag size', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ size: '27 ft x 1 ft x 1 ft', waste_percent: '0' })}`);
  const result = page.locator(out);
  for (const [bag, text] of [['auto', '45 bags of 80 lb'], ['80lb', '45 bags of 80 lb'], ['60lb', '60 bags of 60 lb'], ['50lb', '72 bags of 50 lb'], ['40lb', '90 bags of 40 lb'], ['90lb', '40 bags of 90 lb']]) {
    await page.selectOption('#in-bag_size', bag);
    await expect(result).toContainText(`Bags: ${text}`, { timeout: 15000 });
  }
  await page.fill('#in-size', '1 m x 1 m x 1 m');
  for (const [bag, text] of [['auto', '112 bags of 20 kg'], ['20kg', '112 bags of 20 kg'], ['25kg', '89 bags of 25 kg'], ['30kg', '75 bags of 30 kg'], ['40kg', '56 bags of 40 kg']]) {
    await page.selectOption('#in-bag_size', bag);
    await expect(result).toContainText(`Bags: ${text}`);
  }
});

test('concrete-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ size: '10 ft x 10 ft x 4 in' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Bags: 62', { timeout: 15000 });
  for (const [field, value, message] of [
    ['size', '10 x 10 x 4', 'Size: "10" has no unit. Write 10 ft, 10 in, 10 m'],
    ['size', '1,500 mm x 2 m x 100 mm', 'could be 1500 or 1.500'],
    ['size', '10 ft x 10 ft x 11/2 in', '1 1/2 instead of 11/2'],
    ['size', "10' x 10' x 4'", 'this slab is 4 ft thick'],
    ['size', "6.5' x 10' x 4\"", '6.5 ft (6 ft 6 in) long'],
    ['size', '1,500 ft x 10 ft x 4 in', '1,500 was read as 1500'],
    ['size', '10 ft x 4 in', 'choose Round column or Round slab in the list'],
    ['waste_percent', '0.1', 'Extra for waste: 0.1 could be 0.1% or 10%'],
    ['waste_percent', '51', 'Extra for waste must be a number from 0 to 50'],
    ['waste_percent', '50', 'with 50% extra'],
    ['quantity', '1,000', 'How many must be a whole number from 1 to 10000'],
    ['quantity', '10001', 'How many must be a whole number'],
    ['quantity', '10000', '10,000 slabs, each'],
    ['bag_yield', '0.6', 'Yield per bag: "0.6" has no unit'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).not.toContainText('_');
    await input.fill(before);
    await expect(result).toContainText('Bags: 62');
  }
});

// The page prints a link as an example; it must work as it is.
test('concrete-calculator: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/concrete-calculator/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('Bags: 74 bags, at 0.6 cu ft per bag', { timeout: 15000 });
});

test('concrete-calculator: example chips and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['10 × 12 ft patio, 4 in thick', 'Concrete: 1.63 cu yd (1.25 m³), with 10% extra for waste\nBags: 74 bags of 80 lb'],
    ['40 ft footing', 'Concrete: 1.45 cu yd (1.11 m³), with 10% extra for waste\nBags: 66 bags of 80 lb'],
    ['8 deck piers, 12 in tubes', 'Concrete: 1.02 cu yd (0.783 m³), with 10% extra for waste\nBags: 62 bags of 60 lb'],
    ['3 × 3 m slab, 100 mm thick', 'Concrete: 0.990 m³ (1.29 cu yd), with 10% extra for waste\nBags: 110 bags of 20 kg'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
  await expect(page.locator('#in-waste_percent')).toHaveValue('10');
});
