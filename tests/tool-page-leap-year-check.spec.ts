import { test, expect, fillLarge } from './fixtures';

const url = '/tools/leap-year-check/';
const out = '#tool-output';

// U.S. Naval Observatory, aa.usno.navy.mil/faq/leap_years: 1900 is not a leap year.
test('leap-year-check: exact text for one year', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-years', '1900');
  const result = page.locator(out);
  await expect(result).toContainText('1900 is not a leap year', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'No, 1900 is not a leap year: it has 365 days.\n\n' +
      'Why\n1900 is divisible by 100 but not by 400. Such century years are not leap years, although they are divisible by 4.\n\n' +
      'Nearest leap years\nPrevious: 1896\nNext: 1904\n\n' +
      'Calendar\nGregorian: every year divisible by 4, except those divisible by 100 but not by 400.\n\n' +
      'Notes\n1900 was a leap year where the Julian calendar was still in use, such as in Russia (until 1918).',
  );
});

test('leap-year-check: deep link with every parameter', async ({ page }) => {
  await page.goto(`${url}?years=1900&calendar=julian`);
  await expect(page.locator(out)).toContainText('Yes, 1900 is a leap year: it has 366 days.', { timeout: 15000 });
  await expect(page.locator('#in-years')).toHaveValue('1900');
  await expect(page.locator('#in-calendar')).toHaveValue('julian');
});

test('leap-year-check: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('leap year', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

// Century years: U.S. Naval Observatory. 2000 to 2050: miniwebtool.com gives 13 of 51 years.
test('leap-year-check: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['2028', 'Yes, 2028 is a leap year: it has 366 days.'],
    ['Century years', '1 of 5 years is a leap year: 2000.'],
    ['Leap years from 2000 to 2050', '2000 to 2050 has 13 leap years in 51 years'],
    ['1900 in the Julian calendar', 'Yes, 1900 is a leap year'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('leap-year-check: lists, ranges, years BC and dates', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [years, text] of [
    ['2023\n2024\n2100', '1 of 3 years is a leap year: 2024.'],
    // Python: calendar.leapdays(1896, 1905) is 2.
    ['1904-1896', '1896 to 1904 has 2 leap years in 9 years'],
    ['1904-1896', 'Divisible by 4, but not leap years: 1900'],
    ['44 BC to AD 14', 'in 58 years'],
    // NASA: year 0 is 1 BCE.
    ['0', 'Yes, 1 BC is a leap year'],
    ['-4', '-4 is 5 BC'],
    ['February 29, 2024', 'Only the year of a date is used'],
    ['2023-02-29', '29 February does not exist in 2023'],
    ['1500', 'By the Julian rule, 1500 would be a leap year'],
  ]) {
    await page.fill('#in-years', years);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('leap-year-check: unclear input and mistakes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [years, text] of [
    ['24', 'the century is missing'],
    ['2000-24', 'write both years of a range with four digits'],
    ['1,900', 'the year 1900 or the two entries 1 and 900'],
    ['300 to 200 BC', '300 could be BC or AD'],
    ['1900s', 'write a decade or a century as a range'],
    ['0 BC', 'there is no year 0'],
    ['Zoë 😀', '"Zoë 😀" is not a year'],
  ]) {
    await page.fill('#in-years', years);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-years', '');
  await expect(result).toHaveText('');
});

test('leap-year-check: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const list = (n: number) => Array.from({ length: n }, () => '2024').join('\n');
  await fillLarge(page, '#in-years', list(500));
  await expect(result).toContainText('All 500 years are leap years', { timeout: 30000 });
  await fillLarge(page, '#in-years', list(501));
  await expect(result).toContainText('more than 500 entries', { timeout: 30000 });
  // Python: calendar.leapdays(-99999, 100000) is 48499.
  await page.fill('#in-years', '-99999 to 99999');
  await expect(result).toContainText('has 48499 leap years in 199999 years');
  await expect(result).toContainText('Only the first 1000 leap years are listed.');
  await page.fill('#in-years', '100000');
  await expect(result).toContainText('at most 5 digits');
});
