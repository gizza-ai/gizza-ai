import { test, expect } from './fixtures';

const url = '/tools/ab-test-significance/';
const out = '#tool-output';

// R 4.6.0: prop.test(c(250, 200), c(10000, 10000), correct = FALSE): chi-square 5.6834,
// p = 0.01713, interval 0.00088991 to 0.00911009.
test('ab-test-significance: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-groups', 'control 10000 200\nB 10000 250');
  await expect(result).toContainText('two-sided p: 0.01713', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    `Significant at 95% confidence: the rate of B is higher than that of control.
- Conversion rate: control 2% (200 of 10,000), B 2.5% (250 of 10,000)
- Difference: +0.5 percentage points (95% interval: from +0.08899 to +0.911 points)
- Relative lift: +25% (95% interval: from +4.006% to +50.23%)
- z = 2.3840, two-sided p: 0.01713
- Test: two-proportion z-test (pooled standard error, no continuity correction), the same as a chi-square test (chi-square = 5.6834)

Traffic split: fits the plan. Planned 50% / 50%, actual 50% / 50% (chi-square = 0, p = 1).

Notes:
- Significant means that chance alone is an unlikely explanation. It does not mean that the real lift is the measured one: look at the interval.
- These p-values are valid for one look at a finished test. Checking a running test again and again and stopping at the first significant result finds differences that are not there much more often.`,
  );
});

// R: fisher.test(matrix(c(8, 32, 1, 34), 2), alternative = "greater"): p = 0.0236083; 0.0316663 two-sided.
test('ab-test-significance: deep link, small counts, one-sided', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ groups: 'control 35 1; B 40 8', sides: 'variant-better' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('one-sided p (variant better): 0.02361', { timeout: 15000 });
  await expect(result).toContainText("Fisher's exact test was used instead of the z-test");
  await page.selectOption('#in-sides', 'two-sided');
  await expect(result).toContainText('two-sided p: 0.03167');
});

test('ab-test-significance: several variants, control, confidence and split', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-groups', 'group,conversions,visitors\nB,250,10000\nold page,200,10000\nC,215,10000\nD,205,10000');
  await page.fill('#in-control', 'old page');
  // Three comparisons: 3 x 0.0171258.
  await expect(result).toContainText("two-sided p: 0.01713, after Holm's correction: 0.05138", { timeout: 15000 });
  await expect(result).toContainText('Not significant at 95% confidence: the difference between B and old page could be chance.');
  await page.selectOption('#in-correction', 'none');
  await expect(result).toContainText('Significant at 95% confidence: the rate of B is higher than that of old page.');
  await page.fill('#in-confidence', '99%');
  await expect(result).toContainText('Not significant at 99% confidence: the difference between B and old page');
  await page.fill('#in-planned_split', '40/20/20/20');
  await expect(result).toContainText('Traffic split: WARNING, this does not fit the plan: planned 40% / 20% / 20% / 20%');
  await expect(result).toContainText('enter it under "Planned traffic split"');
});

test('ab-test-significance: errors say what to do', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const fill = (text: string) => page.fill('#in-groups', text);
  await fill('control 200 10000\nB 250 10000');
  await expect(result).toContainText('Groups: the line "control 200 10000" has 10,000 conversions, more than its 200 visitors', { timeout: 15000 });
  await fill('control 10 500 200\nB 10000 250');
  await expect(result).toContainText('could mean 500 visitors, or 10500 with a space in the number');
  await fill('control 10000 200');
  await expect(result).toContainText('there is only one group');
  await fill('control 10000 2%\nB 10000 250');
  await expect(result).toContainText('Every count from 150 to 250 rounds to 2%');
  await page.fill('#in-confidence', '5');
  await expect(result).toContainText('Confidence level: "5" is out of range');
});

test('ab-test-significance: every example runs', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['2% against 2.5%', 'two-sided p: 0.01713'],
    ['Three variants', "after Holm's correction: 0.006866"],
    ['Small test', 'two-sided p: 0.03167'],
    ['Table, 90/10 split', 'the rate of new page is higher than that of original'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});
