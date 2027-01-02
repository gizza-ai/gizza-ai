import { test, expect } from './fixtures';

const url = '/tools/time-duration-calculator/';
const out = '#tool-output';
const answer = '#tool-output .duration-answer';

// 7:45 + 8:30 + 6:50: 125 minutes are 2:05, and 21 + 2 hours are 23.
test('time-duration-calculator: a list of durations', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expression', '7:45\n8:30\n6:50');
  await expect(page.locator(answer)).toHaveText('Result: 23:05:00 (23 h 5 min)', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(0, 9)).toEqual([
    'Result: 23:05:00 (23 h 5 min)',
    '',
    'Decimal hours: 23.0833',
    'Total minutes: 1385',
    'Total seconds: 83100',
    '',
    'How it was read:',
    '7:45: 7 h 45 min',
    '+ 8:30: 8 h 30 min',
  ]);
  await page.fill('#in-expression', '1:30 + 2:45');
  await page.selectOption('#in-colon_format', 'mm:ss');
  await expect(page.locator(answer)).toHaveText('Result: 0:04:15 (4 min 15 s)');
});

test('time-duration-calculator: between clock times, and modes', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expression', '9:15 PM to 6:40 AM');
  await expect(page.locator(answer)).toHaveText('Result: 9:25:00 (9 h 25 min)', { timeout: 15000 });
  await page.fill('#in-expression', '9:00-17:30');
  await expect(page.locator(answer)).toHaveText('Result: 8:30:00 (8 h 30 min)');
  await page.selectOption('#in-mode', 'durations');
  await expect(page.locator(answer)).toHaveText('Result: -8:30:00 (-8 h 30 min)');
});

test('time-duration-calculator: link with a clock time', async ({ page }) => {
  await page.goto(`${url}?expression=${encodeURIComponent('22:30 + 3:45')}&mode=clock`);
  await expect(page.locator(answer)).toHaveText('Result: 02:15 (2:15 AM), the next day', { timeout: 15000 });
});

test('time-duration-calculator: errors say what to change', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-expression', '7:45\n8:3\n6:50');
  await expect(body).toContainText('Line 2: "8:3" needs two digits after each colon, such as 1:05 or 1:05:09.', { timeout: 15000 });
  await page.fill('#in-expression', '9:00 to 5:00');
  await expect(body).toContainText('Write "9:00 to 17:00" if the end is in the afternoon (8:00:00)');
  // 4:07 pm to 8:13 am is 16:06 and 8:13 am to 4:07 pm is 7:54 on omnicalculator.com.
  await page.fill('#in-expression', '4:07 pm - 8:13 am');
  await expect(body).toContainText('Write "4:07 pm to 8:13 am" (16:06:00) if 8:13 am is on the next day, or "8:13 am to 4:07 pm" (7:54:00) if 8:13 am is the start.');
  await page.fill('#in-expression', '1:30, 2:45, 3:1O');
  await expect(body).toContainText('"3:1O" has the letter O where the digit 0 should be. Write 3:10');
  await page.fill('#in-expression', 'total: 1:30 + 2:45');
  await expect(body).toContainText('"total:" is a label. Leave it out');
});

// 9 PM + 2 h = 23:00 in either order; 8 h + 2 h - 15 min = 9:45; 8:30 + 8:00 = 16:30.
test('time-duration-calculator: forms from timesheets', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-expression', '2 h + 9 PM');
  await expect(page.locator(answer)).toHaveText('Result: 23:00 (11:00 PM), the same day', { timeout: 15000 });
  await page.fill('#in-expression', '9am to 5pm, 6pm to 8pm - 15 min');
  await expect(page.locator(answer)).toHaveText('Result: 9:45:00 (9 h 45 min)');
  await page.fill('#in-expression', 'Mon 9:00-17:30\nTue 9:00-17:00');
  await expect(page.locator(answer)).toHaveText('Result: 16:30:00 (16 h 30 min)');
  await page.fill('#in-expression', '1 hour 30 minutes and 15 seconds');
  await expect(page.locator(answer)).toHaveText('Result: 1:30:15 (1 h 30 min 15 s)');
});
