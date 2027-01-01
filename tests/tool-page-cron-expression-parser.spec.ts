import { test, expect } from './fixtures';

const URL = '/tools/cron-expression-parser/';

test('cron-expression-parser: description and fields', async ({ page }) => {
  await page.goto(URL);
  await page.fill('#in-expression', '*/15 9-17 * * MON-FRI');
  const out = page.locator('#tool-output');
  await expect(out).toContainText('Every 15 minutes from 09:00 through 17:45, Monday through Friday', { timeout: 15000 });
  const text = (await out.textContent()) ?? '';
  expect(text).toContain('minute        */15     0, 15, 30, 45\n');
  expect(text).toContain('day of week   MON-FRI  Monday, Tuesday, Wednesday, Thursday, Friday\n');
  expect(text).not.toContain('Check this');

  await page.selectOption('#in-clock', '12h');
  await expect(out).toContainText('Every 15 minutes from 9:00 AM through 5:45 PM, Monday through Friday');
});

test('cron-expression-parser: deep link and the either-day warning', async ({ page }) => {
  await page.goto(`${URL}?expression=${encodeURIComponent('0 0 13 * FRI')}`);
  const out = page.locator('#tool-output');
  await expect(out).toContainText('At 00:00, on day 13 of the month, plus every Friday', { timeout: 15000 });
  await expect(out).toContainText('either one, not only on days that match both');
});

test('cron-expression-parser: example, impossible date and errors', async ({ page }) => {
  await page.goto(URL);
  const out = page.locator('#tool-output');
  await page.getByRole('button', { name: 'Not every 7 days' }).click();
  await expect(out).toContainText('At 00:00, on days 1, 8, 15, 22 and 29 of the month', { timeout: 15000 });

  await page.fill('#in-expression', '0 0 30 2 *');
  await expect(out).toContainText('no such date exists, so it never runs');

  await page.fill('#in-expression', '0 0 12 * * ?');
  await expect(out).toContainText('? is Quartz and AWS EventBridge syntax');

  await page.fill('#in-expression', '0 24 * * *');
  await expect(out).toContainText('"24" is out of range in the hour field: use 0-23. Midnight is hour 0.');

  await page.fill('#in-expression', '');
  await expect(out).toHaveText('');
});

test('cron-expression-parser: at and over the size limit', async ({ page }) => {
  await page.goto(URL);
  const out = page.locator('#tool-output');
  const command = '0 5 * * * ' + 'x'.repeat(990);
  await page.fill('#in-expression', command);
  await expect(out).toContainText('At 05:00, every day', { timeout: 15000 });
  await page.fill('#in-expression', command + 'x');
  await expect(out).toContainText('too long: at most 1000 characters');
});
