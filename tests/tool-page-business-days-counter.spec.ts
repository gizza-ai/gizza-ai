import { test, expect, fillLarge } from './fixtures';

const url = '/tools/business-days-counter/';
const out = '#tool-output';

// 19: numpy.busday_count 2.5.5. 26 December 2026 is a Saturday.
const yearEnd = `19 business days
from Friday, 18 December 2026 to Friday, 15 January 2027, counting both dates.

Calendar days: 29
Weekend days (Saturday, Sunday): -8
Holidays: -2
Business days: 19

Holidays subtracted: 2026-12-25, 2027-01-01
Holidays on a day off: 2026-12-26

Note: 1 holiday is on a weekly day off anyway and not subtracted again. If another day is off instead, add its date to the list.`;

// The examples on Microsoft's NETWORKDAYS page: 110 and 107.
test('business-days-counter: the examples of NETWORKDAYS', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toBeEmpty();
  await page.fill('#in-start_date', '2012-10-01');
  await expect(result).toContainText('Enter end_date', { timeout: 15000 });
  await page.fill('#in-end_date', '2013-03-01');
  await expect(result).toContainText('from Monday, 1 October 2012 to Friday, 1 March 2013, counting both dates.', { timeout: 15000 });
  await expect(result).toContainText('110 business days');
  await expect(result).toContainText('No holidays were entered');
  await page.fill('#in-holidays', '2012-11-22\n2012-12-04\n2013-01-21');
  await expect(result).toContainText('107 business days');
  await expect(result).not.toContainText('Note:');
});

test('business-days-counter: a link with all fields', async ({ page }) => {
  const query = new URLSearchParams({ start_date: '2026-12-18', end_date: '2027-01-15', holidays: '2026-12-25, 2026-12-26, 2027-01-01' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('19 business days', { timeout: 15000 });
  expect((await page.locator(out).textContent())?.trim()).toBe(yearEnd);
  // Excel: NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,2,1),7,{"2006/1/2","2006/1/16"}) is 22.
  const gulf = new URLSearchParams({ start_date: '2006-01-01', end_date: '2006-02-01', weekend_days: 'fri-sat', holidays: '{"2006/1/2","2006/1/16"}' });
  await page.goto(`${url}?${gulf}`);
  await expect(page.locator(out)).toContainText('22 business days', { timeout: 15000 });
});

// Monday 5 to Sunday 11 January 2026.
test('business-days-counter: every choice', async ({ page }) => {
  await page.goto(`${url}?start_date=2026-01-05&end_date=2026-01-09`);
  const result = page.locator(out);
  for (const [include, text] of [
    ['start_only', '4 business days'],
    ['end_only', 'counting the end date but not the start date'],
    ['neither', '3 business days'],
    ['both', '5 business days'],
  ]) {
    await page.selectOption('#in-include_dates', include);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-end_date', '2026-01-11');
  for (const [weekend, text] of [
    ['fri-sat', 'Weekend days (Friday, Saturday): -2'],
    ['thu-fri', 'Weekend days (Thursday, Friday): -2'],
    ['sun-only', 'Weekend days (Sunday): -1'],
    ['fri-only', 'Weekend days (Friday): -1'],
    ['none', 'Weekend days (none): 0'],
    ['sat-sun', 'Weekend days (Saturday, Sunday): -2'],
  ]) {
    await page.selectOption('#in-weekend_days', weekend);
    await expect(result).toContainText(text);
  }
  for (const [days, text] of [
    ['Wed, Sun', '(Wednesday, Sunday): '],
    ['0010001', '1 is a day off. Days off: Wednesday, Sunday.'],
    ['wed-sun', 'or all days from Wednesday to Sunday'],
    ['7', 'is only a number'],
  ]) {
    await page.fill('#in-custom_weekend', days);
    await expect(result).toContainText(text);
  }
});

test('business-days-counter: today, dates in words and mistakes', async ({ page }) => {
  await page.goto(`${url}?start_date=today&end_date=today&weekend_days=none`);
  const result = page.locator(out);
  await expect(result).toContainText('1 business day', { timeout: 15000 });
  const today = await page.evaluate(() => {
    const d = new Date();
    return [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-');
  });
  await expect(result).toContainText(`today is ${today}`);
  await page.goto(`${url}?start_date=9+January+2026&end_date=Jan+5,+2026`);
  await expect(result).toContainText('-5 business days', { timeout: 15000 });
  await expect(result).toContainText('negative, as in NETWORKDAYS');
  await page.goto(`${url}?start_date=3/4/2026&end_date=2026-04-30`);
  await expect(result).toContainText('2026-03-04 (month first) or 2026-04-03 (day first)', { timeout: 15000 });
});

test('business-days-counter: examples and the limit of the holiday list', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Year end with holidays', '19 business days'],
    ['All weekdays of 2026', '261 business days'],
    ['Four-day week, Fridays off', '50 business days'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  const dates = (n: number) => Array.from({ length: n }, (_, i) => new Date(Date.UTC(2026, 0, 1 + i)).toISOString().slice(0, 10)).join('\n');
  await fillLarge(page, '#in-holidays', dates(1000));
  await expect(result).toContainText('Holidays outside the counted dates', { timeout: 15000 });
  await fillLarge(page, '#in-holidays', dates(1001));
  await expect(result).toContainText('more than 1000 dates');
});
