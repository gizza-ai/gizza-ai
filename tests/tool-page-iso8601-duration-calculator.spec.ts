import { test, expect, fillLarge } from './fixtures';

const url = '/tools/iso8601-duration-calculator/';
const out = '#tool-output';
const field = '#in-durations';
const day =
  'Note: A day is counted as 24 hours here. On the day when clocks change it has 23 or 25 hours, and then P1D added to a local time is not the same as PT24H.';

// ISO 8601: PT36H = P1DT12H = 36 x 3600 = 129,600 s.
test('iso8601-duration-calculator: exact text for an ISO duration', async ({ page }) => {
  await page.goto(url);
  await page.fill(field, 'PT36H');
  const result = page.locator(out);
  await expect(result).toContainText('P1DT12H', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    ['PT36H', 'Normalised: P1DT12H', 'In words: 36 hours = 1 day, 12 hours', 'Total seconds: 129,600', 'd:hh:mm:ss: 1:12:00:00', '', day].join('\n'),
  );
});

test('iso8601-duration-calculator: several lines with their sum', async ({ page }) => {
  await page.goto(url);
  await page.fill(field, 'PT1H30M\n45 min\n0:20:30');
  const result = page.locator(out);
  // 90 + 45 + 20.5 minutes = 155.5 minutes = 9,330 s
  await expect(result).toContainText('Sum of 3 durations: PT2H35M30S', { timeout: 15000 });
  await expect(result).toContainText('Total seconds: 9,330');
  await page.fill(field, 'PT1H30M\nP1H');
  await expect(result).toContainText('lacks the T');
  await expect(result).toContainText('1 line could not be read, so there is no sum.');
});

test('iso8601-duration-calculator: deep link, months have a range', async ({ page }) => {
  await page.goto(`${url}?durations=P1M`);
  const result = page.locator(out);
  await expect(result).toContainText('Length: 28 to 31 days', { timeout: 15000 });
  await expect(result).toContainText('1 minute is PT1M.');
  await expect(result).not.toContainText('Total seconds');
  await expect(page.locator(field)).toHaveValue('P1M');
});

test('iso8601-duration-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['PT36H', 'Normalised: P1DT12H'],
    ['90 min to ISO 8601', 'ISO 8601: PT1H30M'],
    ['Add up three', 'Sum of 3 durations: PT2H35M30S'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('iso8601-duration-calculator: errors say what to write', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill(field, 'P1H');
  await expect(result).toContainText('Write PT1H.', { timeout: 15000 });
  await expect(result).toHaveClass(/error/);
  await page.fill(field, '1:30');
  await expect(result).toContainText('Write 1:30:00 for 1 h 30 min, or 1m 30s for 1 min 30 s.');
  await page.fill(field, '1m 30s');
  await expect(result).toContainText('ISO 8601: PT1M30S');
  await expect(result).not.toHaveClass(/error/);
});

test('iso8601-duration-calculator: too many lines are refused', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, field, 'PT1H\n'.repeat(600));
  await expect(page.locator(out)).toContainText('at most 500 can be read at once', { timeout: 15000 });
});
