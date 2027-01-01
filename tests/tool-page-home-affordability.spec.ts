import { test, expect } from './fixtures';

const url = '/tools/home-affordability/';
const out = '#tool-output';
const base = {
  income: '$90,000/year', monthly_debts: '$400', down_payment: '$60,000', interest_rate: '6.5%',
  property_tax: '1.1%', home_insurance: '0.5%', pmi_rate: '0.5%',
};

// Expected values: bisection over whole prices with 50-digit decimals in Python.
test('home-affordability: example of the page, from the link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams(base)}`);
  const result = page.locator(out);
  await expect(result).toContainText('Highest home price: $310,288\n', { timeout: 15000 });
  for (const line of [
    'Loan: $250,288 after a down payment of $60,000 (19.34%)',
    'Monthly housing cost: $2,099.99 (28% of income',
    'What sets the price: the front-end limit',
    '- Loan payment (principal and interest): $1,581.99',
    '- Property tax: $284.43',
    '- Home insurance: $129.29',
    '- Mortgage insurance: $104.29',
    '- Income before tax: $7,500 per month ($90,000 per year)',
    "not a lender's decision",
  ]) {
    await expect(result).toContainText(line);
  }
  await page.fill('#in-monthly_debts', '900');
  await expect(result).toContainText('Highest home price: $284,718\n');
  await expect(result).toContainText('What sets the price: the back-end limit');
  await page.fill('#in-monthly_debts', '400');
  await page.fill('#in-interest_rate', '5.5');
  await expect(result).toContainText('Highest home price: $331,948\n');
  await page.fill('#in-interest_rate', '0');
  await expect(result).toContainText('Highest home price: $506,134\n');
});

// SmartAsset, "How Much House Can I Afford?": 8,000 a month, 1,200 of debts, 36% for all
// debts, 7.23%, 20% down, 1.5% tax and 0.5% insurance: 236,000, to the nearest thousand.
test('home-affordability: typed in, published value', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-front_end_limit')).toHaveValue('28%');
  await page.fill('#in-income', '8000/month');
  await expect(result).toContainText('Still needed: down_payment', { timeout: 15000 });
  await page.fill('#in-monthly_debts', '1200');
  await page.fill('#in-down_payment', '20%');
  await page.fill('#in-interest_rate', '7.23');
  await expect(result).toContainText('Not counted, because nothing was entered: property tax');
  await page.fill('#in-property_tax', '1.5%');
  await page.fill('#in-home_insurance', '0.5%');
  await page.fill('#in-front_end_limit', 'none');
  await expect(result).toContainText('Highest home price: 236,179\n');
  await expect(result).not.toContainText('Not counted');
});

test('home-affordability: no room is a result, not a negative price', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ ...base, monthly_debts: '$3,000' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('No home price fits these limits', { timeout: 15000 });
  await expect(result).toContainText('They would have to fall by more than $300.00 a month');
  await expect(result).not.toHaveClass(/error/);
  // 5 x 188,999: one step further needs mortgage insurance.
  await page.fill('#in-monthly_debts', '0');
  await page.fill('#in-down_payment', '188999');
  await page.fill('#in-interest_rate', '0');
  await page.fill('#in-property_tax', '0');
  await page.fill('#in-home_insurance', '0');
  await page.fill('#in-pmi_rate', '1.2%');
  await expect(result).toContainText('Highest home price: $944,995\n');
  await expect(result).toContainText('What sets the price: the 20% down payment');
});

test('home-affordability: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams(base)}`);
  const result = page.locator(out);
  await expect(result).toContainText('$310,288', { timeout: 15000 });
  for (const [field, value, message] of [
    ['income', '90000', 'Write 90000/year or 90000/month'],
    ['down_payment', '20', 'Write 20% for the percentage'],
    ['interest_rate', '0.065', 'could be 0.065% or 6.5%'],
    ['property_tax', '1.1', 'Write 1.1% for a part of the home price'],
    ['loan_term', '360', 'For months write 360 months'],
    ['back_end_limit', '0.36', 'could be 0.36% or 36%'],
    ['monthly_debts', '1.500', 'could be 1500 or 1.500'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await input.fill(before);
    await expect(result).toContainText('$310,288');
  }
  await page.fill('#in-interest_rate', '6,5');
  await expect(result).toContainText('6,5 was read as 6.5, with a decimal comma');
});

test('home-affordability: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['$90,000 a year, $60,000 down', 'Highest home price: $310,288\n'],
    ['FHA limits (31/43), 3.5% down', 'Highest home price: $236,188\n'],
    ['Two incomes, high debts', 'What sets the price: the back-end limit'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
