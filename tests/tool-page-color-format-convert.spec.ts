import { test, expect } from './fixtures';

// /tools/color-format-convert/ converts colors in-browser (pure wasm).
test('color converter shows all formats for a hex color', async ({ page }) => {
  await page.goto('/tools/color-format-convert/?color=' + encodeURIComponent('#3498db'));
  const out = page.locator('#tool-output');
  await expect(out).toContainText('rgb(52, 152, 219)', { timeout: 15000 });
  await expect(out).toContainText('hsl(204, 70%, 53%)');
  await expect(out).toContainText('cmyk(76%, 31%, 0%, 14%)');
});

test('color converter errors on an invalid color', async ({ page }) => {
  await page.goto('/tools/color-format-convert/');
  await page.fill('#in-color', 'notacolor');
  await expect(page.locator('#tool-output')).toContainText('unrecognized', { timeout: 15000 });
});

test('color converter reads CSS Level 4 syntax and keeps alpha in the hex', async ({ page }) => {
  await page.goto('/tools/color-format-convert/?color=' + encodeURIComponent('rgb(52 152 219 / 0.5)'));
  const out = page.locator('#tool-output');
  // 50% opacity is the hex pair 80.
  await expect(out).toContainText('#3498db80', { timeout: 15000 });
  await expect(out).toContainText('rgba(52, 152, 219, 0.5)');
});
