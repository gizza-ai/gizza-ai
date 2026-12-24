import { test, expect } from './fixtures';

const url = '/tools/retirement-calc/';
const out = '#tool-output';

// Microsoft's help page for FV, example 2: 12 payments of 1000 at 12%/12 give 12,682.50.
test('retirement-calc: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [field, value] of [['annual_return', '6'], ['inflation', '3'], ['withdrawal_rate', '4'], ['plan_to_age', '95']]) {
    await expect(page.locator(`#in-${field}`)).toHaveValue(value);
  }
  await page.fill('#in-current_age', '64');
  await page.fill('#in-retirement_age', '65');
  await page.fill('#in-annual_return', '12');
  await page.fill('#in-inflation', '0');
  await page.fill('#in-withdrawal_rate', '4%');
  await page.fill('#in-retirement_return', '0');
  await page.selectOption('#in-compounding', 'monthly');
  await page.selectOption('#in-schedule', 'none');
  await expect(result).toHaveText('');
  await page.fill('#in-contribution', '1000');
  await expect(result).toContainText('current_savings is missing', { timeout: 15000 });
  await page.fill('#in-current_savings', '0');
  await expect(result).toContainText('Savings at age 65: 12,683', { timeout: 15000 });
  await expect(result).toContainText('runs out at age 90');
  await expect(result).not.toContainText('Savings by age');
  expect(await result.textContent()).toContain('- Savings today: 0\n- Contributions: 12,000\n- Growth: 683\n');
});

// Independent Python decimal program: 774,431.05, 319,055.34 in today's money, 2,581.44 a
// month, 2,427,262.47 needed, and the desired income runs out after 9 years and 2 months.
test('retirement-calc: deep link with a goal', async ({ page }) => {
  const query = new URLSearchParams({ current_age: '35', retirement_age: '65', current_savings: '$50000', contribution: '500', desired_income: '40000' });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('Savings at age 65: $774,431', { timeout: 15000 });
  await expect(result).toContainText("In today's money: $319,055");
  await expect(result).toContainText('$2,581 a month');
  await expect(result).toContainText('Savings needed at 4%: $2,427,262');
  await expect(result).toContainText('Contribution needed: $2,196.06 a month');
  await expect(result).toContainText('runs out at age 74 and 2 months');
  expect(await result.textContent()).toContain('\n 65  $774,431          $319,055\n 70  $845,631          $300,523\n');
});

// financeformulas.net: 2,000 a year growing 5%, 3% return, 5 years: 11,700.75.
test('retirement-calc: every option', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-current_age', '40');
  await page.fill('#in-retirement_age', '45');
  await page.fill('#in-current_savings', '0');
  await page.fill('#in-contribution', '2000');
  await page.selectOption('#in-contribution_frequency', 'annually');
  await page.fill('#in-contribution_growth', '5');
  await page.fill('#in-annual_return', '3');
  await page.fill('#in-plan_to_age', '60');
  await page.selectOption('#in-schedule', 'yearly');
  await expect(result).toContainText('Savings at age 45: 11,701', { timeout: 15000 });
  await expect(result).toContainText('lasts to at least age 60');
  expect(await result.textContent()).toMatch(/\n 46 .*\n 47 /);
  await page.selectOption('#in-schedule', 'five_years');
  await expect(result).not.toContainText(/\n 46 /);
});

test('retirement-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ current_age: '35', retirement_age: '65', current_savings: '1,500' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('1,500 was read as 1500, with a thousands comma', { timeout: 15000 });
  for (const [field, value, message] of [
    ['current_savings', '1.500', 'could be 1500 or 1.500'],
    ['annual_return', '0.07', 'could be 0.07% or 7%'],
    ['contribution', '10%', '10% of a salary'],
    ['contribution', '6000 a year', 'contribution_frequency'],
    ['retirement_age', '30', 'not the number of years until then'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await input.fill(before);
    await expect(result).toContainText('Savings at age 65');
  }
});

test('retirement-calc: example chips give the results on the page', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Start at 35', 'Savings at age 65: $774,431'],
    ['Goal of $40,000 a year', 'Goal: $40,000 a year'],
    ['Already retired', 'Savings at age 65: $600,000'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
