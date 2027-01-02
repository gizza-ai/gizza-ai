import { test, expect } from './fixtures';

const url = '/tools/stair-calculator/';
const out = '#tool-output';

// 2700 / 180 = 15; 14 x 250 = 3500; √(2700² + 3500²) = 4420.4; atan(180 / 250) = 35.75°
test('stair-calculator: metric flight', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-rise', '2700 mm');
  // Only the rise: a list with the going for which 2 x 180 + going is 600 to 640 mm
  await expect(page.locator(out)).toContainText(/\n +15 +180 +240 +280\n/, { timeout: 15000 });
  await page.fill('#in-max_riser', '180 mm');
  await page.fill('#in-going', '250 mm');
  await expect(page.locator(out)).toContainText('15 risers of 180 mm and 14 treads of 250 mm', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.split('\n').slice(0, 21)).toEqual([
    '15 risers of 180 mm and 14 treads of 250 mm',
    '',
    'Total rise: 2700 mm',
    'Risers: 15 (2700 ÷ 180)',
    'Treads: 14 (one fewer: the upper floor is the last step)',
    'Riser height: 180 mm',
    'Going (tread depth without nosing): 250 mm (as entered)',
    'Total run: 3500 mm',
    'Stringer length: 4420.4 mm (√(rise² + run²), before cutting)',
    'Along the step corners: 4312.8 mm (14 × √(riser² + going²))',
    'Angle: 35.75° (riser against going)',
    'Comfort, 2 × riser + going: 610 mm, within the rule of thumb of 600 to 640 mm',
    '',
    'Your limits',
    'Maximum riser 180 mm: met.',
    '',
    'Steps, in mm',
    'Height is from the lower floor, Mark is the same to the nearest 1 mm, Distance is from the first riser.',
    'Step  Height  Mark  Distance',
    '   1     180   180         0',
    '   2     360   360       250',
  ]);
  expect(text).toContain('\n  15    2700  2700      3500\n');
  expect(text).toContain('check the local building code');

  await page.selectOption('#in-top_step', 'level_tread');
  await expect(page.locator(out)).toContainText('15 risers of 180 mm and 15 treads of 250 mm');
  await expect(page.locator(out)).toContainText('Total run: 3750 mm');
});

// 108 / 7.75 = 13.9, so 14 risers of 7.714 in; 13 x 10 = 130; √(108² + 130²) = 169.01
test('stair-calculator: link with feet and inches', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ rise: "9'", max_riser: '7 3/4 in', going: '10 in' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('14 risers of 7.714 in and 13 treads of 10 in', { timeout: 15000 });
  await expect(result).toContainText(`Total run: 130 in (10' 10")`);
  await expect(result).toContainText('Stringer length: 169.01 in');
  await expect(result).toContainText('14 times 7 11/16 in is 107.625 in, 0.375 in short of the total rise');
});

test('stair-calculator: messages name the field and say what to do', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-rise', '2.7');
  await page.fill('#in-risers', '15');
  await page.fill('#in-run', '3.5 m');
  const body = page.locator('body');
  await expect(body).toContainText('Total rise: "2.7" has no unit. Add mm, cm, m, ft or in. Write 2700 mm, 2.7 m, 108 in or 9 ft', { timeout: 15000 });
  await page.fill('#in-rise', '2,700 mm');
  await expect(page.locator(out)).toContainText('Going (tread depth without nosing): 250 mm (3500 ÷ 14)');
  await expect(page.locator(out)).toContainText('Total rise: 2,700 mm was read as 2700 mm, not as 2.7 mm.');
  // A number field would pass this on as empty.
  await page.fill('#in-risers', '15 steps');
  await expect(body).toContainText('Number of risers: "15 steps" is not a whole number from 2 to 200');
});
