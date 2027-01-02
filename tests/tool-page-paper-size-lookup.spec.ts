import { test, expect } from './fixtures';

const url = '/tools/paper-size-lookup/';
const out = '#tool-output';

// ISO 216: A4 is 210 × 297 mm; ÷ 25.4 × 300 = 2480.3 × 3507.9.
test('paper-size-lookup: a name in all units', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-paper', 'DIN A4');
  await expect(page.locator('#tool-output .paper-answer')).toHaveText('A4: 210 × 297 mm', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(0, 12)).toEqual([
    'A4: 210 × 297 mm',
    '',
    'A4, portrait (ISO 216)',
    'Millimeters: 210 × 297 mm',
    'Inches: 8.27 × 11.69 in',
    'Pixels at 300 DPI: 2480 × 3508 px',
    'Points (1/72 in): 595 × 842 pt (unrounded 595.28 × 841.89)',
    'Area: 623.7 cm² = 0.06237 m² = 96.67 sq in',
    'Aspect ratio: 1 : 1.4143',
    '',
    'Pixels of A4 at other resolutions',
    '- 72 DPI: 595 × 842 px',
  ]);
  await expect(page.locator(out)).toContainText('No DPI was given, so the pixels are for 300 DPI.');
  await page.fill('#in-dpi', '96 dpi');
  await expect(page.locator(out)).toContainText('Pixels at 96 DPI: 794 × 1123 px');
});

test('paper-size-lookup: link with sides in landscape', async ({ page }) => {
  await page.goto(`${url}?paper=11x8.5&dpi=300`);
  await expect(page.locator('#tool-output .paper-answer')).toHaveText('11 × 8.5 in is Letter (279.4 × 215.9 mm)', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Pixels at 300 DPI: 3300 × 2550 px');
  await expect(page.locator(out)).toContainText('The sides were read in inches, because that gives Letter.');
});

// 182 − 176 = 6 and 257 − 250 = 7.
test('paper-size-lookup: nearest size, and pixels without a DPI', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-paper', '182 x 257 mm');
  await expect(page.locator(out)).toContainText('The nearest is B5 (176 × 250 mm): yours is 6 mm wider and 7 mm taller', { timeout: 15000 });
  await page.fill('#in-paper', '2480 x 3508 px');
  await expect(page.locator('#tool-output .paper-answer')).toHaveText('2480 × 3508 px is A2 at 150 DPI or A4 at 300 DPI');
  await expect(page.locator(out)).toContainText('- 300 DPI: 209.97 × 297.01 mm (A4, rounded)');
});

test('paper-size-lookup: unclear input is refused', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-paper', '74x105');
  await expect(body).toContainText('"74x105" has no unit. It could be A7 in mm or A10 in pt', { timeout: 15000 });
  await page.fill('#in-paper', 'JIS B5');
  await expect(body).toContainText('"JIS B5" is a JIS size. This tool has only the ISO sizes.');
  await page.fill('#in-paper', 'A4');
  await page.fill('#in-dpi', 'abc');
  await expect(body).toContainText('DPI: "abc" is not a resolution that can be read.');
});
