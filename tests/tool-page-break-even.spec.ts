import { test, expect } from './fixtures';

const url = '/tools/break-even/';
const out = '#tool-output';

// Printed in OpenStax, Principles of Managerial Accounting, 3.2 (Hicks Manufacturing):
// 225 units, $22,500; 425 units and $42,500 for $16,000; $6,000 profit at 300 units.
test('break-even: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-fixed_costs', '$18,000');
  await page.fill('#in-price', '$100');
  await expect(result).toHaveText('');
  await page.fill('#in-variable_cost', '$20');
  await expect(result).toContainText('225 units', { timeout: 15000 });
  await page.fill('#in-target_profit', '$16,000');
  await page.fill('#in-expected_units', '300');
  await expect(result).toContainText('Margin of safety');
  expect(await result.textContent()).toBe(
    [
      'Break-even point: 225 units',
      'Break-even revenue: $22,500',
      '',
      'Variable cost per unit: $20',
      'Contribution margin per unit: $80 (80% of the price)',
      '',
      'For a profit of $16,000: 425 units',
      'Revenue for that: $42,500',
      '',
      'At 300 units: revenue $30,000, total costs $24,000, a profit of $6,000',
      'Margin of safety: 75 units, $7,500 or 25% of these sales',
      'Lowest price without a loss at 300 units: $80',
      '',
      'Profit at other sales:',
      '- 0 units: revenue $0, a loss of $18,000',
      '- 112 units: revenue $11,200, a loss of $9,040',
      '- 225 units: revenue $22,500, no profit and no loss',
      '- 337 units: revenue $33,700, a profit of $8,960',
      '- 450 units: revenue $45,000, a profit of $18,000',
      '',
      'Calculation:',
      '- Contribution margin per unit = price − variable cost = $100 − $20 = $80',
      '- Break-even units = fixed costs ÷ contribution margin = $18,000 ÷ $80 = 225 units',
      '- Break-even revenue = fixed costs × price ÷ contribution margin = $18,000 × $100 ÷ $80 = $22,500',
      '- Units for the target profit = (fixed costs + target profit) ÷ contribution margin = ($18,000 + $16,000) ÷ $80 = 425 units',
      '',
      'Notes:',
      '- fixed_costs: 18,000 was read as 18000, with a thousands comma. If you mean 18.000, write 18.0000.',
      '- target_profit: 16,000 was read as 16000, with a thousands comma. If you mean 16.000, write 16.0000.',
    ].join('\n'),
  );
});

// OpenStax 3.3, Back Door Café: 1,125 units, $4,218.75, net income $825.
test('break-even: deep link', async ({ page }) => {
  const query = new URLSearchParams({ fixed_costs: '2475', price: '3.75', variable_cost: '1.55', expected_units: '1500' });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('Break-even point: 1,125 units', { timeout: 15000 });
  await expect(result).toContainText('Break-even revenue: 4,218.75');
  await expect(result).toContainText('a profit of 825');
});

test('break-even: the link example works', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool break-even \"18000\" 'price=100' 'variable_cost=20'");
  const link = ((await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '').trim();
  await page.goto(link.slice(link.indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Break-even point: 225 units', { timeout: 15000 });
});

test('break-even: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Product with a target profit', 'For a profit of $16,000: 425 units'],
    // Printed on pearson.com/channels/calculators/break-even-point-calculator: 2,424.24,
    // rounded up to 2,425, and a margin of safety of 375 (13.4%).
    ['Coffee shop', '2,425 units (2,424.2424 rounded up)'],
    // By hand: 1950 ÷ (50 − 13.75) = 53.793
    ['Online shop with card fees', '54 units (53.7931 rounded up)'],
    // Same page: $6,000 ÷ 0.70 = $8,571
    ['Variable cost in percent', 'Break-even revenue: 8,571.43 (86 units bring in 8,600)'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
  await expect(page.locator(out)).not.toContainText('For a profit of');
});

test('break-even: no break-even point, loss and zero', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-fixed_costs', '18000');
  await page.fill('#in-price', '20');
  await page.fill('#in-variable_cost', '25');
  await expect(result).toContainText('no break-even point', { timeout: 15000 });
  await page.fill('#in-expected_units', '1000');
  // By hand: 25 + 18000 ÷ 1000
  await expect(result).toContainText('at least 43');
  await page.fill('#in-price', '100');
  await page.fill('#in-variable_cost', '20');
  // OpenStax 3.2: 175 units are a loss of $4,000.
  await page.fill('#in-expected_units', '175');
  await expect(result).toContainText('a loss of 4,000');
  await expect(result).toContainText('Below break-even by 50 units');
  await page.fill('#in-fixed_costs', '0');
  await expect(result).toContainText('every unit sold makes a profit');
  await page.fill('#in-price', '0');
  await expect(result).toContainText('price is 0');
});

test('break-even: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-price', '10');
  await page.fill('#in-variable_cost', '5');
  for (const [fixed, text] of [
    ['1.500', 'could be 1500 or 1.500'],
    ['1,500', '1,500 was read as 1500'],
    ['12,5', 'with a decimal comma'],
    ['1200 450', 'put + between them'],
    ['2M', 'a thousand or a million'],
    ['3000/month', 'same period'],
    ['(500)', 'brackets'],
    ['-500', 'is negative'],
    ['é', 'is not a number'],
    ['1200 + 450', 'Break-even point: 330 units'],
    ['9'.repeat(201), 'At most 200 characters'],
    ['9'.repeat(13), 'At most 12 digits'],
  ]) {
    await page.fill('#in-fixed_costs', fixed);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-fixed_costs', '500');
  await page.fill('#in-target_profit', '10%');
  await expect(result).toContainText('of revenue or of costs');
  await page.fill('#in-target_profit', '');
  await page.fill('#in-variable_cost', '5000');
  await expect(result).toContainText('not the total for all units');
});
