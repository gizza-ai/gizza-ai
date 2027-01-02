import { test, expect, fillLarge } from './fixtures';

const url = '/tools/easter-date/';
const out = '#tool-output';

// Dates: python-dateutil 4.0.0, easter() with EASTER_WESTERN, EASTER_ORTHODOX and EASTER_JULIAN,
// and datetime.timedelta for the other days.
test('easter-date: exact text for one year', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-years', '2027');
  const result = page.locator(out);
  await expect(result).toContainText('Western Easter 2027', { timeout: 15000 });
  await expect(result.locator('.easter-table')).toHaveCount(2);
  const text = (await result.textContent()) ?? '';
  expect(text.slice(0, text.indexOf('\n\nNotes'))).toBe(
    [
      'Western Easter 2027: Sunday 28 March 2027.',
      'Orthodox Easter 2027: Sunday 2 May 2027 (19 April in the Julian calendar).',
      'Orthodox Easter is 5 weeks later than Western Easter.',
      '',
      'Western 2027    Gregorian',
      'Ash Wednesday   Wed 10 Feb',
      'Palm Sunday     Sun 21 Mar',
      'Good Friday     Fri 26 Mar',
      'Easter Sunday   Sun 28 Mar',
      'Easter Monday   Mon 29 Mar',
      'Ascension       Thu 6 May',
      'Pentecost       Sun 16 May',
      'Whit Monday     Mon 17 May',
      'Corpus Christi  Thu 27 May',
      '',
      'Orthodox 2027    Gregorian   Julian',
      'Clean Monday     Mon 15 Mar  2 Mar',
      'Ash Wednesday*   Wed 17 Mar  4 Mar',
      'Palm Sunday      Sun 25 Apr  12 Apr',
      'Good Friday      Fri 30 Apr  17 Apr',
      'Easter Sunday    Sun 2 May   19 Apr',
      'Easter Monday    Mon 3 May   20 Apr',
      'Ascension        Thu 10 Jun  28 May',
      'Pentecost        Sun 20 Jun  7 Jun',
      'Whit Monday      Mon 21 Jun  8 Jun',
      'Corpus Christi*  Thu 1 Jul   18 Jun',
    ].join('\n'),
  );
});

test('easter-date: deep link with every parameter', async ({ page }) => {
  await page.goto(`${url}?years=2027&church=orthodox&day=pentecost`);
  const result = page.locator(out);
  await expect(result).toContainText('Julian calendar', { timeout: 15000 });
  expect(await result.textContent()).toBe('Orthodox Pentecost 2027: Sunday 20 June 2027 (7 June in the Julian calendar).');
  await expect(page.locator('#in-church')).toHaveValue('orthodox');
  await expect(page.locator('#in-day')).toHaveValue('pentecost');
});

// The page makes this link and the command from the placeholder.
test('easter-date: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Western and Orthodox Easter in 7 years.', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('easter-date: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['2027', 'Western Easter 2027: Sunday 28 March 2027.'],
    ['Easter from 2025 to 2035', 'on the same day in 4 of them: 2025, 2028, 2031 and 2034.'],
    ['Good Friday from 2027 to 2032', '2032  Fri 26 Mar'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text.replace(/ +/g, ' '), { timeout: 15000 });
  }
});

test('easter-date: this year', async ({ page }) => {
  await page.goto(url);
  await page.click('#this-year');
  const year = new Date().getFullYear();
  await expect(page.locator('#in-years')).toHaveValue(String(year));
  await expect(page.locator(out)).toContainText(`Western Easter ${year}: Sunday`, { timeout: 15000 });
});

test('easter-date: lists and ranges', async ({ page }) => {
  await page.goto(url);
  await page.selectOption('#in-day', 'easter_sunday');
  const result = page.locator(out);
  for (const [years, text] of [
    ['2008\n2038', '2008 Sun 23 Mar Sun 27 Apr 14 Apr 5 weeks'],
    ['2038, 2008', '2038 Sun 25 Apr Sun 25 Apr 12 Apr same day'],
    ['2030-2025', 'The later year came first'],
    ['1700', 'Britain and its colonies'],
  ]) {
    await page.fill('#in-years', years);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('easter-date: unclear input and mistakes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [years, text] of [
    ['27', 'has no century'],
    ['2025-30', 'both years of a range with four digits'],
    ['2,027', 'if you mean the year 2027'],
    ['2025 2026', 'no clear separator'],
    ['2027-03-28', 'Of a date, enter only the year'],
    ['1582', 'The Gregorian calendar began on 15 October 1582'],
    ['4100', 'is after 4099'],
    ['Zoë 😀', '"Zoë 😀" is not a year'],
  ]) {
    await page.fill('#in-years', years);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
  }
  await page.fill('#in-years', '');
  await expect(result).toHaveText('');
});

test('easter-date: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-years', '1583 to 2082');
  await expect(result).toContainText('1583 to 2082 (500 years)', { timeout: 30000 });
  await page.fill('#in-years', '1583 to 2083');
  await expect(result).toContainText('more than 500 years');
  await fillLarge(page, '#in-years', '2027,'.repeat(4001));
  await expect(result).toContainText('longer than 20000 characters');
});
