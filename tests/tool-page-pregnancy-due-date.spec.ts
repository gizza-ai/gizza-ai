import { test, expect } from './fixtures';
import type { Page } from '@playwright/test';

const url = '/tools/pregnancy-due-date/';
const out = '#tool-output';

async function open(page: Page, query = '') {
  // A fixed day, so that "today" has known answers.
  await page.clock.setFixedTime(new Date(2026, 11, 24, 12));
  await page.goto(url + query);
}

// 280, 14, 98, 196, 259, 273 and 294 days after 2026-09-16: Python's datetime.
test('pregnancy-due-date: exact text for a last period, as of today', async ({ page }) => {
  await open(page);
  await expect(page.locator('#in-as_of')).toHaveValue('2026-12-24');
  await page.fill('#in-date', '2026-09-16');
  const result = page.locator(out);
  await expect(result).toContainText('Due date', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Due date: Wednesday, 23 June 2027\n\nOn Thursday, 24 December 2026 (today):\n' +
      'Gestational age: 14 weeks 1 day (in week 15)\nTrimester: second\n181 days until the due date\n\n' +
      'Weeks are counted from: 16 September 2026\nConception (estimated): 30 September 2026\n' +
      'Second trimester starts (14 weeks): 23 December 2026\nThird trimester starts (28 weeks): 31 March 2027\n' +
      'Early term starts (37 weeks): 2 June 2027\nFull term starts (39 weeks): 16 June 2027\n' +
      'Postterm starts (42 weeks): 7 July 2027',
  );
});

// ajdesigner.com/pregnancy-due-date: 1 January 2026 gives 8 October 2026.
test('pregnancy-due-date: deep link', async ({ page }) => {
  await open(page, '?date=2026-01-01&as_of=2026-04-08');
  const result = page.locator(out);
  await expect(result).toContainText('Thursday, 8 October 2026', { timeout: 15000 });
  // ACOG: the first trimester includes 13 weeks 6 days.
  await expect(result).toContainText('13 weeks 6 days (in week 14)');
  await expect(result).toContainText('Trimester: first');
  await expect(result).toContainText('8 April 2026 (not today)');
});

test('pregnancy-due-date: every method', async ({ page }) => {
  await open(page);
  const result = page.locator(out);
  // ACOG Committee Opinion 700: 263 and 261 days for day-3 and day-5 embryos; dates from Python.
  for (const [method, date, due] of [
    ['last_period', '2026-03-01', '6 December 2026'],
    ['conception', '2026-06-15', '8 March 2027'],
    ['ivf_day3', '2026-03-01', '19 November 2026'],
    ['ivf_day5', '2026-03-01', '17 November 2026'],
    ['ivf_day6', '2026-03-01', '16 November 2026'],
    ['due_date', '2027-06-23', '23 June 2027'],
  ]) {
    await page.selectOption('#in-method', method);
    await page.fill('#in-date', date);
    await expect(result).toContainText(new RegExp(`Due date: \\w+, ${due}`), { timeout: 15000 });
  }
  await expect(result).toContainText('14 weeks 1 day');
});

test('pregnancy-due-date: cycle length and its limits', async ({ page }) => {
  await open(page, '?date=2026-01-01&as_of=2026-02-01');
  const result = page.locator(out);
  // ajdesigner.com: add 4 days for a 32-day cycle.
  await page.fill('#in-cycle_length', '32');
  await expect(result).toContainText('12 October 2026', { timeout: 15000 });
  await expect(result).toContainText('4 days later');
  for (const ok of ['20', '45']) {
    await page.fill('#in-cycle_length', ok);
    await expect(result).toContainText(`For a ${ok}-day cycle`);
  }
  for (const bad of ['5', '19', '46']) {
    await page.fill('#in-cycle_length', bad);
    await expect(result).toContainText(`"${bad}" is not a whole number of days from 20 to 45`);
  }
  await expect(result).toContainText('not the days of bleeding');
});

test('pregnancy-due-date: dates that give no gestational age', async ({ page }) => {
  await open(page);
  const result = page.locator(out);
  await page.fill('#in-date', '2027-01-01');
  await expect(result).toContainText('is after 2026-12-24', { timeout: 15000 });
  await page.fill('#in-date', '2025-09-16');
  await expect(result).toContainText('check the year');
  await page.fill('#in-date', '1899-12-31');
  await expect(result).toContainText('from 1900 to 2200');
  // A cleared day is not silently today.
  await page.fill('#in-date', '2026-09-16');
  await page.fill('#in-as_of', '');
  await expect(result).toContainText('Choose the date for the gestational age');
});

test('pregnancy-due-date: example chips and generated examples', async ({ page }) => {
  await open(page);
  const result = page.locator(out);
  for (const [name, text] of [
    ['Last period 16 Sep 2026', '23 June 2027'],
    ['32-day cycle', '27 June 2027'],
    ['Conception 15 Jun 2026', '8 March 2027'],
    ['Day-5 transfer 1 Mar 2026', '17 November 2026'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool pregnancy-due-date');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(result).toContainText('Wednesday, 23 June 2027', { timeout: 15000 });
});
