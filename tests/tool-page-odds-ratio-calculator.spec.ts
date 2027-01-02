import { test, expect } from './fixtures';

const url = '/tools/odds-ratio-calculator/';
const out = '#tool-output';

// SciPy 1.18.1 and statsmodels 0.15.0 for [[20, 80], [10, 90]].
test('odds-ratio-calculator: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-table', 'Treated: 20/100\nControl: 10/100');
  await expect(result).toContainText('Odds ratio: 2.25', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    `Table, read as events/total:
- Group 1 (Treated): 20 events, 80 non-events, total 100, risk 20%
- Group 2 (Control): 10 events, 90 non-events, total 100, risk 10%

Results with 95% confidence intervals:
- Odds ratio: 2.25 (0.9943 to 5.092)
- Relative risk: 2 (0.9866 to 4.054)
- Risk difference: 0.1 (0.002002 to 0.198), or 10 percentage points
- Number needed to harm, or to treat if the event is wanted: 10 (5.051 to 499.6). That is one event more for every 10 people in group 1 (Treated)
Relative risk = risk in group 1 (Treated) ÷ risk in group 2 (Control). The odds ratio also divides group 1 by group 2, and the difference is group 1 − group 2.

Two-sided tests:
- Fisher's exact test: p = 0.07343
- Chi-square without correction: 3.922, p = 0.04767
- Chi-square with Yates's correction: 3.176, p = 0.07471
At 0.05 the results DISAGREE, so report all of them. A difference is shown by: the chi-square p, the interval of the risk difference. Not by: Fisher's p, the p with Yates's correction, the interval of the odds ratio, the interval of the relative risk.`,
  );
});

// SciPy: relative_risk(20, 100, 10, 100).confidence_interval(0.9) is 1.10527 to 3.61904.
test('odds-ratio-calculator: deep link with columns and confidence', async ({ page }) => {
  const table = ',Treated,Control\nEvent,20,10\nNo event,80,90';
  await page.goto(`${url}?${new URLSearchParams({ table, groups_in: 'columns', confidence: '90' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Relative risk: 2 (1.105 to 3.619)', { timeout: 15000 });
  await page.selectOption('#in-groups_in', 'rows');
  await expect(result).toContainText('Set "The groups are in" to Columns');
});

test('odds-ratio-calculator: errors say what to do', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [text, message] of [
    ['20 100\n10 100', 'For totals write 20/100 and 10/100'],
    ['20%\n10%', 'Percentages cannot be used'],
    ['Treated: 20/100', 'There is only one line with counts'],
    ['1,500\n1,200', 'one large number or two counts'],
  ]) {
    await page.fill('#in-table', text);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await page.fill('#in-table', '20 80\n10 90');
  await expect(result).toContainText('read as events and non-events. If the second number is the total of a group, write 20/80');
  await page.fill('#in-confidence', '0.95');
  await expect(result).toContainText('Write 95 for 95%');
});

test('odds-ratio-calculator: every example runs', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['20 of 100 against 10 of 100', 'Odds ratio: 2.25 (0.9943 to 5.092)'],
    ['Table with totals', 'Relative risk: 0.4412 ('],
    ['A zero in the table', 'Odds ratio: 16.24 (0.8091 to 325.9), with 0.5 added to each cell'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

// Vaccine 20/100 against no vaccine 10/100 by hand: 0.2 ÷ 0.1 = 2, not 66.67% ÷ 47.06%.
test('odds-ratio-calculator: outcomes in the lines are not read as groups', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-table', ',Vaccine,No vaccine\nInfected,20,10\nNot infected,80,90');
  await expect(result).toContainText('Set "The groups are in" to Columns', { timeout: 15000 });
  await page.selectOption('#in-groups_in', 'columns');
  await expect(result).toContainText('Relative risk: 2 (');
  // 20/100 against 10/120: (20 × 110) ÷ (80 × 10) = 2.75.
  await page.selectOption('#in-groups_in', 'rows');
  await page.fill('#in-table', 'Group, Events, Total N\nA, 20, 100\nB, 10, 120');
  await expect(result).toContainText('Odds ratio: 2.75 (');
  await page.fill('#in-table', 'Group, Y, N\nA, 20, 80\nB, 10, 90');
  await expect(result).toContainText('N can mean "no" or the total number');
});
