import { test, expect } from './fixtures';

// /tools/percentage-calculator/ answers the five everyday percentage questions
// in-browser (pure wasm) and renders the result as pretty-printed JSON.

test('percentage-calculator computes percent_of', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/');
  await page.selectOption('#in-mode', 'percent_of');
  await page.fill('#in-percent', '15');
  await page.fill('#in-base', '200');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('"mode": "percent_of"', { timeout: 15000 });
  await expect(out).toContainText('"value": 30.0');
  await expect(out).toContainText('15% of 200 = 30');
});

test('percentage-calculator computes what_percent', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/');
  await page.selectOption('#in-mode', 'what_percent');
  await page.fill('#in-part', '30');
  await page.fill('#in-whole', '200');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('"mode": "what_percent"', { timeout: 15000 });
  await expect(out).toContainText('"value": 15.0');
  await expect(out).toContainText('30 is 15% of 200');
});

test('percentage-calculator computes percent change', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/?mode=change&from=200&to=230');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('"mode": "change"', { timeout: 15000 });
  await expect(out).toContainText('"value": 15.0');
  await expect(out).toContainText('"name": "absolute_change"');
  await expect(out).toContainText('15% increase');
});

test('percentage-calculator applies a percent change', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/');
  await page.selectOption('#in-mode', 'apply_change');
  await page.fill('#in-base', '200');
  await page.fill('#in-percent', '15');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('"mode": "apply_change"', { timeout: 15000 });
  await expect(out).toContainText('"value": 230.0');
  await expect(out).toContainText('200 increased by 15% = 230');
});

test('percentage-calculator computes percent_of_total with remaining', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/?mode=percent_of_total&value=30&total=200');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('"mode": "percent_of_total"', { timeout: 15000 });
  await expect(out).toContainText('"value": 15.0');
  await expect(out).toContainText('"name": "remaining"');
  await expect(out).toContainText('"value": 85.0');
});

test('percentage-calculator deep-links mode + numbers via query params', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/?mode=change&from=50&to=40');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('"mode": "change"', { timeout: 15000 });
  await expect(out).toContainText('"value": -20.0');
  await expect(out).toContainText('decrease');
});

test('percentage-calculator shows a prompt before any number is entered', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('Enter the numbers', { timeout: 15000 });
});

test('percentage-calculator says what to type when the browser drops 15%', async ({ page }) => {
  // The field is type="number", so the browser empties it instead of passing "15%" on.
  await page.goto('/tools/percentage-calculator/?mode=percent_of&percent=15%25&base=200');
  await expect(page.locator('body')).toContainText('enter plain digits, e.g. 15, not 15%', { timeout: 15000 });
  await page.fill('#in-percent', '15');
  await expect(page.locator('#tool-output')).toContainText('15% of 200 = 30');
});

test('percentage-calculator explains a change from zero', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/?mode=change&from=0&to=5');
  await expect(page.locator('body')).toContainText('a percent change from 0 is undefined', { timeout: 15000 });
});

test('percentage-calculator keeps small answers, no-change wording and negative starts', async ({ page }) => {
  const out = page.locator('#tool-output');
  // 1 / 8e9 * 100 = 1.25e-8
  await page.goto('/tools/percentage-calculator/?mode=what_percent&part=1&whole=8000000000');
  await expect(out).toContainText('1 is 0.0000000125% of 8000000000', { timeout: 15000 });
  await page.goto('/tools/percentage-calculator/?mode=change&from=3&to=3');
  await expect(out).toContainText('from 3 to 3 is no change (0%)', { timeout: 15000 });
  // (50 - -50) / |-50| * 100 = 200, and the page states that formula.
  await page.goto('/tools/percentage-calculator/?mode=change&from=-50&to=50');
  await expect(out).toContainText('200% increase', { timeout: 15000 });
  await expect(page.locator('body')).toContainText('(to − from)/|from| · 100');
});

test('percentage-calculator reports an answer that is too large', async ({ page }) => {
  await page.goto('/tools/percentage-calculator/?mode=percent_of&percent=1e308&base=1e308');
  await expect(page.locator('body')).toContainText('too large to calculate', { timeout: 15000 });
});
