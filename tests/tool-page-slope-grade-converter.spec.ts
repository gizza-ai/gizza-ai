import { test, expect } from './fixtures';

const url = '/tools/slope-grade-converter/';
const out = '#tool-output';

// 1728.org/gradient.htm: 1 in 20 is 5% and 2.8624 degrees.
test('slope-grade-converter: exact result for a percentage', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-slope', '5%');
  await expect(result).toContainText('5% = 2.86°', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    '5% = 2.86° = 1:20 (rise to run)\nRead as: 5%, rise over run\n\n- Percent grade: 5%\n- Degrees: 2.86° (2°51′45″)\n- Ratio, rise to run: 1:20\n- Ratio, horizontal to vertical: 20:1\n- Roof pitch, rise over 12: 0.6/12\n- Per mille: 50‰\n- Rise over slope length: 4.99%\n- Slope length for each 1 of run: 1.0012',
  );
});

// ADA 405.2 (1:12 is 8.33%), 1728.org (30 degrees is 57.735%), roofobservations.com (4/12 is 18.43 degrees, 6/12 is 26.57).
test('slope-grade-converter: every way to write a slope', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [slope, text] of [
    ['1:12', '8.33% = 4.76° = 1:12'],
    ['1 in 12', '8.33% = 4.76° = 1:12'],
    ['1 to 12', '8.33% = 4.76° = 1:12'],
    ['30 deg', '57.74% = 30°'],
    ['30°', '57.74% = 30°'],
    ['4°45\'49"', '8.33% = 4.76° = 1:12'],
    ['100%', '100% = 45° = 1:1'],
    ['50‰', '5% = 2.86° = 1:20'],
    ['4/12', '33.33% = 18.43° = 1:3'],
    ['2H:1V', '50% = 26.57° = 1:2'],
    ['1/4 in per ft', '2.08% = 1.19° = 1:48'],
    ['5 mm/m', '0.5% = 0.286° = 1:200'],
    ['-5%', '-5% = -2.86° = -1:20 (rise to run), downhill'],
    ['0%', '0% = 0°, flat'],
    ['2,5%', '2,5 was read as 2.5'],
  ]) {
    await page.fill('#in-slope', slope);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});

test('slope-grade-converter: the order of a ratio', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ slope: '2:1' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('200% = 63.43°', { timeout: 15000 });
  await expect(result).toContainText('Read as: 2:1, 2 up for 1 of run');
  await expect(result).toContainText('choose Horizontal to vertical as Order of a ratio: 50% or 26.57°');
  await page.selectOption('#in-ratio_order', 'run_to_rise');
  await expect(result).toContainText('50% = 26.57° = 1:2');
  await expect(result).toContainText('Read as: 2:1, 1 up for 2 of run');
  await expect(result).not.toContainText('Notes');
  await page.fill('#in-slope', '4/12');
  await expect(result).toContainText('Write 4:12 for run to rise, or change it to Rise to run');
});

// 1728.org/gradient.htm: 30 degrees is 50% of the slope length; 396 ft in 3 miles is 2.5% over 15,844.95 ft.
test('slope-grade-converter: slope length and rise and run', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ slope: '50%', grade_basis: 'slope_length' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('57.74% = 30°', { timeout: 15000 });
  await expect(result).toContainText('Read as: 50%, rise over slope length');
  await page.fill('#in-slope', '100%');
  await expect(result).toContainText('Choose Horizontal run in the last list');
  await page.selectOption('#in-grade_basis', 'run');
  await page.fill('#in-slope', '');
  await page.fill('#in-rise', '396 ft');
  await page.fill('#in-run', '15840 ft');
  await expect(result).toContainText('2.5% = 1.43° = 1:40');
  await expect(result).toContainText('Slope length: 15844.949 ft');
  await page.fill('#in-run', '');
  await expect(result).toContainText('Only rise is given');
  await page.fill('#in-slope_length', '15844.95 ft');
  await expect(result).toContainText('2.5% = 1.43° = 1:40');
});

test('slope-grade-converter: unclear or impossible input is refused', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [field, value, message] of [
    ['slope', '5', 'Slope: "5" has no unit. Write 5% (percent), 5 deg (degrees)'],
    ['slope', '1,500%', 'could be 1500 or 1.500'],
    ['slope', '4-12', 'could be the ratio 4:12 or a range from 4 to 12'],
    ['slope', '1 in 20 ft', 'Write 1 in per 20 ft, or 1 ft per 20 ft'],
    ['slope', '1/4 pitch', 'rise over the whole width of the roof'],
    ['slope', '90 deg', 'a vertical line has no grade'],
    ['slope', '1000001%', 'steeper than 1000000%'],
    ['slope', '5 ft', 'is a length, not a slope'],
    ['slope', '9'.repeat(201), 'At most 200 characters'],
    ['rise', '5%', 'Rise: "5%" is a slope, not a length'],
    ['slope_length', '0 ft', 'must be above 0'],
  ]) {
    await page.fill(`#in-${field}`, value);
    await expect(result).toContainText(message, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
    await expect(result).not.toContainText('_');
    await page.fill(`#in-${field}`, '');
    await expect(result).toHaveText('');
  }
  await page.fill('#in-slope', '1000000%');
  await expect(result).toContainText('1000000% = 89.99°');
});

// The page prints a link as an example; it must work as it is.
test('slope-grade-converter: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/slope-grade-converter/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('8.33% = 4.76° = 1:12', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('slope-grade-converter: example chips and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['5% grade', '5% = 2.86° = 1:20'],
    ['1:12 ramp, 30 in high', 'Run: 360 in (30 ft)'],
    // roofobservations.com: 4/12 has a rafter factor of 1.054.
    ['4/12 roof, 12 ft run', 'Slope length: 12.649 ft (12 ft 7.79 in)'],
    ['2:1 embankment', '50% = 26.57° = 1:2'],
    ['1.5 m rise over 20 m', '7.5% = 4.29° = 1:13.33'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
});
