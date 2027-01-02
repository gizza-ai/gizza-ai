import { test, expect } from './fixtures';

const url = '/tools/screen-size-calculator/';
const out = '#tool-output';
const answer = '#tool-output .screen-answer';

// Python: 55 × 16 ÷ hypot(16, 9) = 47.9367; 55 × 9 ÷ hypot(16, 9) = 26.9644; area 1292.58 in² = 8339.2 cm².
test('screen-size-calculator: a 55 inch TV', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-diagonal', '55"');
  await page.fill('#in-aspect_ratio', '16:9');
  await expect(page.locator(answer)).toHaveText('55 in, 16:9: 47.94 × 26.96 in (121.8 × 68.5 cm)', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n')).toEqual([
    '55 in, 16:9: 47.94 × 26.96 in (121.8 × 68.5 cm)',
    '',
    'Width       47.94 in      121.8 cm',
    'Height      26.96 in      68.5 cm',
    'Diagonal    55 in         139.7 cm',
    'Area        1,292.6 in²   8,339.2 cm²',
    'Ratio       16:9 (1.778:1)',
    '',
    'Steps',
    '- width = 55 × 16 ÷ √(16² + 9²) ≈ 47.94 in',
    '- height = 55 × 9 ÷ √(16² + 9²) ≈ 26.96 in',
  ]);
});

// Python: hypot(2560, 1440) ÷ 27 = 108.7855; 25.4 ÷ 108.7855 = 0.23349.
test('screen-size-calculator: link with a resolution', async ({ page }) => {
  await page.goto(`${url}?diagonal=27%20in&resolution=2560x1440`);
  await expect(page.locator(answer)).toHaveText('27 in, 16:9: 23.53 × 13.24 in (59.8 × 33.6 cm), 108.79 PPI', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('0.2335 mm');
});

// Python: (65 ÷ 55)² − 1 = 0.39669
test('screen-size-calculator: two screens, and a second one without a shape', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-diagonal', '55 in');
  await page.fill('#in-diagonal_2', '65 in');
  await expect(page.locator(answer)).toHaveText('Screen 2 has 39.7% more area than screen 1 and is 18.2% wider', { timeout: 15000 });
  await page.fill('#in-resolution', '3440x1440');
  await expect(page.locator('body')).toContainText('Give "Screen 2: aspect ratio", such as 16:9, or "Screen 2: resolution".');
});

// Python: hypot(122, 69) ÷ 2.54 = 55.1813
test('screen-size-calculator: measured sides, and unclear input', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-width', '122 cm');
  await page.fill('#in-height', '69');
  await expect(body).toContainText('Write 69 cm or 69 in', { timeout: 15000 });
  await page.fill('#in-height', '69 cm');
  await expect(page.locator(answer)).toHaveText('122 cm × 69 cm: diagonal 55.18 in (140.2 cm)');
  await page.fill('#in-width', '');
  await page.fill('#in-height', '');
  await page.fill('#in-diagonal', '139');
  await expect(body).toContainText('write 139 cm, 139 mm or 139 in');
  await page.fill('#in-diagonal', '27 in');
  await page.fill('#in-resolution', '1440p');
  await expect(body).toContainText('2560x1440 or 3440x1440');
});

// The example link on the page has every field: all of it fits, and a wrong width does not.
test('screen-size-calculator: a width next to the diagonal', async ({ page }) => {
  await page.goto(`${url}?diagonal=55%20in&aspect_ratio=16%3A9&resolution=3840x2160&width=121.8%20cm&height=68.5%20cm&diagonal_2=65%20in&aspect_ratio_2=16%3A9&resolution_2=3840x2160`);
  await expect(page.locator(answer)).toHaveText('Screen 2 has 39.7% more area than screen 1 and is 18.2% wider', { timeout: 15000 });
  await page.fill('#in-width', '100 cm');
  await expect(page.locator('body')).toContainText('Width 100 cm does not fit the diagonal: with 55 in and 16:9 the width is 47.94 in (121.8 cm)');
});
