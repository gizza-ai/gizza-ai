import { test, expect } from './fixtures';

const url = '/tools/margin-markup-calculator/';
const out = '#tool-output';

// 75 ÷ 0.6 = 125; 50 ÷ 75 = 66.67%; 75 × 1.4 = 105
test('margin-markup-calculator: price from cost and margin', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-cost', '$75');
  await page.fill('#in-margin', '40');
  await expect(page.locator(out)).toContainText('Price = 125.00', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Price = 125.00, profit = 50.00, markup ≈ 66.67%',
      '',
      'Cost = 75.00',
      'Selling price = 125.00',
      'Profit = 50.00',
      'Margin = 40% of the price',
      'Markup ≈ 66.67% of the cost',
      '',
      'Formulas:',
      'Price = cost ÷ (1 − margin) = 75.00 ÷ (1 − 40%) = 125.00',
      'Profit = price − cost = 125.00 − 75.00 = 50.00',
      'Margin = (price − cost) ÷ price = 50.00 ÷ 125.00 = 40%',
      'Markup = (price − cost) ÷ cost = 50.00 ÷ 75.00 ≈ 66.67%',
      '',
      'How the input was read:',
      'cost: $75  →  75.00',
      'margin: 40  →  40% of the price without tax',
      '',
      'Notes:',
      '40% is a margin here. With a markup of 40%, the price would be 105.00.',
    ].join('\n'),
  );
});

// 120 ÷ 1.2 = 100; (100 − 60) ÷ 100 = 40%
test('margin-markup-calculator: tax from a link, then without the box', async ({ page }) => {
  await page.goto(`${url}?cost=60&price=120&tax_rate=20&price_includes_tax=true`);
  const result = page.locator(out);
  await expect(result).toContainText('Price without tax = 100.00, profit = 40.00, margin = 40%', { timeout: 15000 });
  await page.uncheck('#in-price_includes_tax');
  await expect(result).toContainText('Price with tax = 144.00, profit = 60.00, margin = 50%, markup = 100%', { timeout: 15000 });
  await expect(result).toContainText('read as the price without tax');
});

// 0.5 ÷ 1.5 = 33.33%; (80 − 60) ÷ 80 = 25%
test('margin-markup-calculator: examples', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: '50% markup as a margin' }).click();
  await expect(result).toContainText('Margin ≈ 33.33%', { timeout: 15000 });
  await page.getByRole('button', { name: 'Margin left after 20% off' }).click();
  await expect(result).toContainText('After 20% off: price = 80.00, margin = 25%', { timeout: 15000 });
});

test('margin-markup-calculator: impossible and unclear input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-cost', '60');
  await page.fill('#in-margin', '100');
  await expect(result).toContainText('A margin of 100% or more is impossible with a cost above zero', { timeout: 15000 });
  await page.fill('#in-margin', '0.4');
  await expect(result).toContainText('can mean 40% or 0.4%. Write it with the percent sign', { timeout: 15000 });
  await page.fill('#in-margin', '');
  await expect(result).toContainText('Only the cost is filled in', { timeout: 15000 });
});

// The link that the page shows as an example: all fields, which agree with each other
test('margin-markup-calculator: link with every value', async ({ page }) => {
  await page.goto(`${url}?margin=40%25&markup=66.67%25&cost=75&price=125&profit=50&tax_rate=0%25&price_includes_tax=true&discount=20%25&decimals=auto`);
  await expect(page.locator(out)).toContainText('After 20% off: price without tax = 100.00, price with tax = 100.00, margin = 25%', { timeout: 15000 });
});
