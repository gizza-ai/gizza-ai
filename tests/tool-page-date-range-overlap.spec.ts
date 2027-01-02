import { test, expect, fillLarge } from './fixtures';

const url = '/tools/date-range-overlap/';
const out = '#tool-output';

// tooosall.uk, "Date Range Overlap", gives the same ranges 5 shared days, 1 to 5 February.
test('date-range-overlap: exact text for two ranges', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-ranges', '2026-01-10 to 2026-02-05\n2026-02-01 to 2026-03-01');
  const result = page.locator(out);
  await expect(result).toContainText('overlap for 5 days', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Yes, Range 1 and Range 2 overlap for 5 days: 2026-02-01 to 2026-02-05.\n\n' +
      "Relation\nRange 1 starts first and ends during Range 2. (Allen's interval relation: overlaps)\n\n" +
      'Ranges\nRange 1: 2026-01-10 to 2026-02-05 (27 days)\nRange 2: 2026-02-01 to 2026-03-01 (29 days)\n\n' +
      'Merged\n2026-01-10 to 2026-03-01 (51 days)\n\n' +
      'How it was read\nWhole dates: the end day is included, so 5 to 7 January is 3 days.',
  );
});

// exceljet.net, "Calculate date overlap in days": 30 days in June 2024.
test('date-range-overlap: deep link with every parameter', async ({ page }) => {
  const ranges = encodeURIComponent('5/1/2024 to 7/1/2024\n6/1/2024 to 6/30/2024');
  await page.goto(`${url}?ranges=${ranges}&end=included&date_order=month_first`);
  await expect(page.locator(out)).toContainText('overlap for 30 days: 2024-06-01 to 2024-06-30', { timeout: 15000 });
  await expect(page.locator('#in-end')).toHaveValue('included');
  await expect(page.locator('#in-date_order')).toHaveValue('month_first');
});

test('date-range-overlap: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  // By hand: 10 - 8 + 1.
  await expect(page.locator(out)).toContainText('Anna and Ben overlap for 3 days', { timeout: 15000 });
});

// By hand. London 14:00+01:00 is 13:00 UTC; New York 10:00-04:00 is 14:00 UTC.
test('date-range-overlap: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Two holidays', 'Anna and Ben overlap for 3 days: 2026-01-08 to 2026-01-10.'],
    ['Hotel stays, same changeover day', 'No, Smith and Jones do not overlap, but there is no gap either'],
    ['Calls in two time zones', 'overlap for 30 minutes: 2026-06-01 15:00+01:00 to 2026-06-01 15:30+01:00.'],
    ['Find clashes in a list', '2 of 6 pairs overlap. No time is shared by all 4 ranges.'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
  for (const text of ['Design and Build: 2026-03-16 to 2026-03-20 (5 days)', 'Build and Test: 2026-04-13 to 2026-04-17 (5 days)', 'Gaps\n2026-05-01 to 2026-05-03 (3 days)']) {
    expect(await page.locator(out).textContent()).toContain(text);
  }
});

test('date-range-overlap: each rule for the end', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-ranges', '2026-01-05 to 2026-01-07\n2026-01-07 to 2026-01-09');
  await expect(result).toContainText('overlap for 1 day: 2026-01-07', { timeout: 15000 });
  await expect(result).toContainText('with end set to excluded, Range 1 and Range 2 would not overlap');
  await page.selectOption('#in-end', 'excluded');
  await expect(result).toContainText('do not overlap, but there is no gap');
  await expect(result).toContainText('Range 1: 2026-01-05 to 2026-01-07 (2 days)');
  await page.fill('#in-ranges', '2026-01-05 09:00 to 10:00\n2026-01-05 10:00 to 11:00');
  await expect(result).toContainText('the end time is not included');
  await page.selectOption('#in-end', 'included');
  await expect(result).toContainText('they share only the moment 2026-01-05 10:00.');
  await page.selectOption('#in-end', 'auto');
  await expect(result).toContainText('do not overlap, but there is no gap');
});

test('date-range-overlap: unclear dates and mistakes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const other = '\n2026-01-01 to 2026-12-31';
  await page.fill('#in-ranges', `03/04/2026 to 05/04/2026${other}`);
  await expect(result).toContainText('2026-04-03 (day first) or 2026-03-04 (month first)', { timeout: 15000 });
  await page.selectOption('#in-date_order', 'day_first');
  await expect(result).toContainText('overlap for 3 days: 2026-04-03 to 2026-04-05');
  await page.selectOption('#in-date_order', 'month_first');
  await expect(result).toContainText('2026-03-04 to 2026-05-04');
  await page.selectOption('#in-date_order', 'auto');
  for (const [ranges, text] of [
    ['2026-02-28 to 2026-02-29', '2026-02 has the days 1 to 28'],
    ['2026-01-09 to 2026-01-05', 'the end is before the start'],
    ['2026-01-05 09:00-12:00', 'put " to " before the end time'],
    ['2026-01-05 09:00 to 2026-01-05 10:00 EST', 'write the UTC offset instead'],
    ['Zoë 😀, 2026-01-05, 2026-01-09', 'Zoë 😀 and Range 2 overlap for 5 days'],
  ]) {
    await page.fill('#in-ranges', ranges + other);
    await expect(result).toContainText(text);
  }
  await page.fill('#in-ranges', '2026-01-05 to 2026-01-09');
  await expect(result).toContainText('There is only one.');
});

test('date-range-overlap: limit of 200 ranges', async ({ page }) => {
  await page.goto(url);
  const list = (n: number) => Array.from({ length: n }, (_, i) => `R${i}, 2026-01-01, 2026-01-05`).join('\n');
  await fillLarge(page, '#in-ranges', list(200));
  await expect(page.locator(out)).toContainText('19900 of 19900 pairs overlap.', { timeout: 30000 });
  await expect(page.locator(out)).toContainText('Only the first 500 of 19900 overlapping pairs are listed.');
  await fillLarge(page, '#in-ranges', list(201));
  await expect(page.locator(out)).toContainText('There are more than 200 ranges.', { timeout: 30000 });
});
