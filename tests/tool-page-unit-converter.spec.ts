import { test, expect } from './fixtures';

test('unit-converter page converts km to miles', async ({ page }) => {
  await page.goto('/tools/unit-converter/');
  await page.fill('#in-value', '5');
  await page.fill('#in-from', 'km');
  await page.fill('#in-to', 'miles');
  await expect(page.locator('#tool-output')).toContainText('3.106855961187 mile', {
    timeout: 15000,
  });
});

test('unit-converter page converts celsius to fahrenheit', async ({ page }) => {
  await page.goto('/tools/unit-converter/');
  await page.fill('#in-value', '100');
  await page.fill('#in-from', 'celsius');
  await page.fill('#in-to', 'fahrenheit');
  await expect(page.locator('#tool-output')).toContainText('212 fahrenheit', {
    timeout: 15000,
  });
});

for (const [value, from, to, want] of [
  // US cup = 236.5882365 ml, square foot = 0.3048 m squared, 8 bits = 1 byte.
  ['2', 'cups', 'ml', '2 cup-us = 473.176473 millilitre'],
  ['1', 'square foot', 'm²', '1 square-foot = 0.09290304 square-metre'],
  ['100', 'Mb', 'MB', '100 megabit = 12.5 megabyte'],
  ['1', 'ton', 'kg', 'us-ton'],
  ['1', 'celsius', 'metre', 'cannot convert celsius (temperature) to metre (length)'],
]) {
  test(`unit-converter page: ${value} ${from} to ${to}`, async ({ page }) => {
    await page.goto('/tools/unit-converter/');
    await page.fill('#in-value', value);
    await page.fill('#in-from', from);
    await page.fill('#in-to', to);
    await expect(page.locator('#tool-output')).toContainText(want, { timeout: 15000 });
  });
}
