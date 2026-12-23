import { test, expect, fillLarge } from './fixtures';

const url = '/tools/julian-date/';
const out = '#tool-output';

// JD 2451545 at 2000-01-01 12:00: Meeus, Astronomical Algorithms, p. 62; weekday and day
// of the year: NASA/JPL JD Date/Time Converter.
test('julian-date: exact text for a date', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-input', '2000-01-01 12:00');
  const result = page.locator(out);
  await expect(result).toContainText('2451545', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    '2451545\n\nDate read as: 2000-01-01 12:00:00 UT\nModified Julian Date (MJD): 51544.5\n' +
      'Julian Day Number of this date (JD at noon): 2451545\nWeekday: Saturday\nDay of the year: 1\n' +
      'Gregorian calendar: 2000-01-01\nJulian calendar: 1999-12-19',
  );
});

// Meeus, example 7.c: JD 2436116.31 is 1957 October 4.81, which is 19:26:24.
test('julian-date: deep link from a JD', async ({ page }) => {
  await page.goto(`${url}?input=2436116.31`);
  const result = page.locator(out);
  await expect(result).toContainText('1957-10-04 19:26:24 UT', { timeout: 15000 });
  await expect(result).toContainText('Weekday: Friday');
});

test('julian-date: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText('gizza tool julian-date "2000-01-01 12:00"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Modified Julian Date (MJD): 51544.5', { timeout: 15000 });
});

test('julian-date: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['2000-01-01 12:00', '2451545'],
    ['JD 2460310.75', '2024-01-01 06:00:00 UT'],
    ['MJD 60310', '2024-01-01 00:00:00 UT'],
    ['15 March 44 BC', '1705425.5'],
    // US Naval Observatory: the days begin at JD 2299159.5 and 2299160.5.
    ['The change of calendar in 1582', '1582-10-15 00:00:00 UT = JD 2299160.5'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('julian-date: now follows the clock', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Now', exact: true }).click();
  const result = page.locator(out);
  await expect(result).toContainText('current time in UT', { timeout: 15000 });
  const jd = Number(((await result.textContent()) ?? '').split('\n')[0]);
  // The Unix epoch is JD 2440587.5. Two minutes of tolerance.
  expect(Math.abs(jd - (Date.now() / 86_400_000 + 2440587.5))).toBeLessThan(2 / 1440);
});

test('julian-date: every option', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-input', '60310');
  await expect(result).toContainText('could be a Julian Date', { timeout: 15000 });
  await page.selectOption('#in-number_type', 'mjd');
  await expect(result).toContainText('2024-01-01 00:00:00 UT');
  await page.selectOption('#in-number_type', 'jd');
  await expect(result).toContainText('-4547-02-13 12:00:00 UT');

  await page.fill('#in-input', '1582-10-10');
  await expect(result).toContainText('left out');
  // ERFA and jdcal.
  await page.selectOption('#in-calendar', 'gregorian');
  await expect(result).toContainText('2299155.5');
  await page.selectOption('#in-calendar', 'julian');
  await expect(result).toContainText('2299165.5');
  await page.selectOption('#in-calendar', 'historical');

  await page.fill('#in-input', '03/04/2024');
  await expect(result).toContainText('could be 2024-03-04 or 2024-04-03');
  await page.selectOption('#in-date_order', 'mdy');
  await expect(result).toContainText('Date read as: 2024-03-04');
  await page.selectOption('#in-date_order', 'dmy');
  await expect(result).toContainText('Date read as: 2024-04-03');
});

test('julian-date: doubtful input is refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, text] of [
    ['2024060', 'enter 2024-060'],
    ['2024-060', 'which is 2024-02-29'],
    ['60,310', 'not a single plain number'],
    ['4 Oct 57', 'not a full date'],
    ['2026-12-24 12:00-05:00', '2461399.20833333'],
    ['2026-12-24 12:00 EST', 'UTC offset'],
    ['2026-12-24', 'At noon, the JD is 2461399'],
    ['1066-10-14', 'Read as a date in the Julian calendar'],
    ['é😀', 'cannot be read'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('julian-date: list limit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-input', '2451545\n'.repeat(500));
  await expect(result).toContainText('JD 2451545 = 2000-01-01 12:00:00 UT', { timeout: 15000 });
  expect(((await result.textContent()) ?? '').split('\n')).toHaveLength(500);
  await fillLarge(page, '#in-input', '2451545\n'.repeat(501));
  await expect(result).toContainText('Convert at most 500', { timeout: 15000 });
});
