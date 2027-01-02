import { test, expect } from './fixtures';

const url = '/tools/lottery-odds-calculator/';
const out = '#tool-output';
const late = { timeout: 15000 };

// Expected values: powerball.com/powerball-prize-chart
test('lottery-odds-calculator: all tiers, and the kind of bonus must be chosen', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-bonus')).toHaveValue('', late);
  await page.fill('#in-main', '5 of 69');
  await expect(result).toContainText('Choose the kind of bonus ball', late);
  await expect(result).not.toHaveClass(/error/);
  await page.selectOption('#in-bonus', 'second_pool');
  await expect(result).toContainText('such as 1 of 26', late);
  await page.fill('#in-extra', '1 of 26');
  await page.fill('#in-paying', '5+1, 5, 4+1, 4, 3+1, 3, 2+1, 1+1, 0+1');
  await expect(result.locator('.lo-answer')).toHaveText(
    'Jackpot: 1 in 292,201,338 (odds of 292,201,337 to 1 against) Any prize: 1 in 24.87 (4.021%)',
    late,
  );
  const rows = result.locator('table').first().locator('tbody tr.lo-pays');
  expect(await rows.evaluateAll((all) => all.map((r) => [...r.children].map((c) => c.textContent).filter((_, i) => i < 2)))).toEqual([
    ['5 + 1', '292,201,338'],
    ['5 + 0', '11,688,053.52'],
    ['4 + 1', '913,129.18'],
    ['4 + 0', '36,525.17'],
    ['3 + 1', '14,494.11'],
    ['3 + 0', '579.76'],
    ['2 + 1', '701.33'],
    ['1 + 1', '91.98'],
    ['0 + 1', '38.32'],
  ]);
});

// 6 of 49: five and the bonus 2,330,636, five without it 55,491.33, exactly three 56.66
test('lottery-odds-calculator: link with a bonus ball from the same pool', async ({ page }) => {
  await page.goto(`${url}?main=6%2F49&bonus=same_pool&extra=1`);
  const tables = page.locator(`${out} table`);
  await expect(tables.first()).toContainText('2,330,636', late);
  await expect(page.locator('#in-bonus')).toHaveValue('same_pool');
  await expect(tables.first().locator('tbody tr').nth(2)).toHaveText(/^5 \+ 0\s*55,491\.33\s*0\.001802%\s*252$/);
  await expect(tables.nth(1).locator('tbody tr').nth(3)).toHaveText(/^3\s*56\.66\s*1\.765%\s*246,820$/);
});

// The first link has the form of the example on the page: every field filled in.
test('lottery-odds-calculator: links without a bonus ball', async ({ page }) => {
  await page.goto(`${url}?main=5%20of%2069&bonus=none&extra=none&paying=5%2C%204%2C%203`);
  await expect(page.locator(out)).toContainText('Jackpot: 1 in 11,238,513', late);
  await page.goto(`${url}?main=6+of+59&bonus=none`);
  await expect(page.locator('#in-bonus')).toHaveValue('none', late);
  await expect(page.locator(out)).toContainText('Jackpot: 1 in 45,057,474', late);
  await expect(page.locator(`${out} table`)).toHaveCount(1);
});

test('lottery-odds-calculator: examples, error and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: /EuroMillions/ }).click();
  await expect(result).toContainText('Jackpot: 1 in 139,838,160', late);
  await page.fill('#in-main', '50 of 5');
  await expect(result).toHaveClass(/error/, late);
  await expect(result).toContainText('How many you pick comes first');
  await page.click('#tool-reset');
  await expect(page.locator('#in-bonus')).toHaveValue('');
  await expect(result).toHaveText('');
});
