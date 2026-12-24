import { test, expect } from './fixtures';

// /tools/descriptive-stats/ computes stats in-browser (pure wasm).
test('descriptive-stats reports mean/median/mode/std dev', async ({ page }) => {
  await page.goto('/tools/descriptive-stats/');
  await page.fill('#in-numbers', '2, 4, 4, 4, 5, 5, 7, 9');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('mean: 5', { timeout: 15000 });
  await expect(out).toContainText('median: 4.5');
  await expect(out).toContainText('mode: 4');
  await expect(out).toContainText('std dev (pop): 2');
});

test('descriptive-stats rejects thousands separators and keeps small variances', async ({ page }) => {
  await page.goto('/tools/descriptive-stats/');
  const out = page.locator('#tool-output');
  await page.fill('#in-numbers', '0.0012 0.0015 0.0011');
  // Exact: 2.888...e-8 (Python fractions).
  await expect(out).toContainText('variance (pop): 2.88889e-8', { timeout: 15000 });
  await page.fill('#in-numbers', '45,000, 52,000, 61,500');
  await expect(page.locator('body')).toContainText('could be one number or several');
  await expect(out).not.toContainText('count: 6');
});

test('descriptive-stats shows n/a for the sample figures of one number', async ({ page }) => {
  await page.goto('/tools/descriptive-stats/');
  await page.fill('#in-numbers', '5');
  await expect(page.locator('#tool-output')).toContainText('std dev (sample): n/a', { timeout: 15000 });
});
