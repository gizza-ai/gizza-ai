import { test, expect } from './fixtures';

const url = '/tools/discord-timestamp/';
const out = '#tool-output';
const main = '.dts-code';

test.use({ timezoneId: 'America/Chicago', permissions: ['clipboard-read', 'clipboard-write'] });

// Discord's developer documentation, "Timestamp Styles": the examples for <t:1618953630>.
const TABLE = [
  ['F', 'Tuesday, April 20, 2021 at 16:20'],
  ['f', 'April 20, 2021 at 16:20'],
  ['D', 'April 20, 2021'],
  ['d', '20/04/2021'],
  ['T', '16:20:30'],
  ['t', '16:20'],
  ['S', '20/04/2021, 16:20:30'],
  ['s', '20/04/2021, 16:20'],
];

test('discord-timestamp: all styles, in the time zone of the device', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('#in-timezone')).toHaveValue('America/Chicago');
  await page.fill('#in-datetime', '2021-04-20 16:20:30');
  await expect(page.locator(main)).toHaveText('<t:1618953630:F>', { timeout: 15000 });
  await expect(page.locator('.dts-when')).toHaveText('2021-04-20 16:20:30 in America/Chicago (UTC-05:00), 2021-04-20 21:20:30 UTC');
  const rows = page.locator('.dts-table tr');
  await expect(rows).toHaveCount(9);
  for (const [i, [style, example]] of TABLE.entries()) {
    await expect(rows.nth(i).locator('code')).toHaveText(`<t:1618953630:${style}>`);
    expect(await rows.nth(i).locator('td').first().evaluate((td) => td.firstChild?.textContent)).toBe(example);
    await page.selectOption('#in-style', style);
    await expect(page.locator(main)).toHaveText(`<t:1618953630:${style}>`);
  }
  await expect(rows.nth(8)).toContainText('years ago');
  await page.selectOption('#in-style', 'R');
  await expect(page.locator(main)).toHaveText('<t:1618953630:R>');
});

test('discord-timestamp: copy buttons', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-datetime', '<t:1618953630:R>');
  const row = page.getByRole('button', { name: 'Copy <t:1618953630:d>', exact: true });
  await row.click();
  await expect(row).toHaveText('Copied');
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('<t:1618953630:d>');
  // Also when the result changes every second, right after typing.
  await page.fill('#in-datetime', 'in 2 hours');
  await expect(page.locator('.dts-table')).toContainText('in 2 hours');
  await page.locator('.dts-main .dts-copy').click();
  await expect(page.locator('.dts-main .dts-copy')).toHaveText('Copied');
  await page.fill('#in-datetime', '<t:1618953630:R>');
  await expect(page.locator('.dts-notes')).toContainText('style R (relative time)');
  await page.locator('.dts-main .dts-copy').click();
  await expect(page.locator('.dts-main .dts-copy')).toHaveText('Copied');
  await expect(page.locator(main)).toHaveText('<t:1618953630:F>');
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('<t:1618953630:F>');
});

test('discord-timestamp: fits a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await page.goto(`${url}?datetime=<t:253370764799:F>&timezone=America/Argentina/ComodRivadavia`);
  await expect(page.locator(main)).toBeVisible({ timeout: 15000 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
});

// Python zoneinfo: 2027-03-10 14:00 is 1804705200 in New York.
test('discord-timestamp: deep link', async ({ page }) => {
  await page.goto(`${url}?datetime=2027-03-10+14:00&timezone=America/New_York&style=t`);
  await expect(page.locator(main)).toHaveText('<t:1804705200:t>', { timeout: 15000 });
});

test('discord-timestamp: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool discord-timestamp "2027-03-10 14:00"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(main)).toHaveText(/^<t:18047\d{5}:F>$/, { timeout: 15000 });
});

test('discord-timestamp: date picker', async ({ page }) => {
  await page.goto(url);
  await page.selectOption('#in-style', 'f');
  await page.fill('#in-timezone', 'America/New_York');
  await page.fill('#dts-picker', '2027-03-10T14:00');
  await expect(page.locator('#in-datetime')).toHaveValue('2027-03-10 14:00');
  await expect(page.locator(main)).toHaveText('<t:1804705200:f>', { timeout: 15000 });
  await page.click('#tool-reset');
  await expect(page.locator('#dts-picker')).toHaveValue('');
  await expect(page.locator('#in-datetime')).toHaveValue('');
  await expect(page.locator('#in-timezone')).toHaveValue('America/Chicago');
  await expect(page.locator(out)).toBeEmpty();
});

test('discord-timestamp: example chips', async ({ page }) => {
  await page.goto(url);
  const unix = async () => Number(((await page.locator(main).textContent()) ?? '').split(':')[1]);
  const chip = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await chip('Now');
  await expect(page.locator(main)).toHaveText(/:F>$/, { timeout: 15000 });
  expect(Math.abs((await unix()) - Date.now() / 1000)).toBeLessThan(60);
  await chip('Countdown of 1 hour');
  await expect(page.locator(main)).toHaveText(/:R>$/);
  expect(Math.abs((await unix()) - Date.now() / 1000 - 3600)).toBeLessThan(60);
  await expect(page.locator('.dts-table')).toContainText('in 1 hour');
  await chip('Tomorrow at 8 PM');
  await expect(page.locator('.dts-when')).toContainText('20:00:00 in America/Chicago');
  await chip('10 March 2027, 2 PM in New York');
  await expect(page.locator(main)).toHaveText('<t:1804705200:F>');
  await chip('Read an existing code');
  await expect(page.locator(main)).toHaveText('<t:1618953630:R>');
});

test('discord-timestamp: doubtful and wrong input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [text, message] of [
    ['03/04/2027', '2027-03-04 (month first) or 2027-04-03 (day first)'],
    ['2027-03-14 02:30', 'does not exist in America/Chicago'],
    ['2027-02-29', '28 days'],
    ['2027-03-10 14:00 EST', 'several meanings'],
    ['2027-03-10 9:00-11:00', 'could be a start and an end'],
    ['2027-03-10 14:00:5', 'as in 14:00:05'],
    ['é'.repeat(201), '200 characters'],
  ]) {
    await page.fill('#in-datetime', text);
    await expect(result).toContainText(message, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
  }
  await page.fill('#in-datetime', '2027-03-10');
  await expect(result).not.toHaveClass(/error/);
  await expect(page.locator('.dts-notes')).toContainText('00:00 at the start of the day');
  await page.fill('#in-timezone', 'Berlin');
  await page.locator('#in-timezone').blur();
  await expect(result).toContainText('Did you mean Europe/Berlin?');
});

// GNU date: 1798155540 is 2026-12-24 23:39 UTC, 17:39 in Chicago and 2026-12-25 08:39 in Tokyo;
// 2026-12-26 14:00+09:00 is 1798261200.
test('discord-timestamp: tomorrow is a day in the zone of the time', async ({ page }) => {
  await page.clock.setFixedTime(new Date(1798155540 * 1000));
  await page.goto(url);
  await page.fill('#in-datetime', 'tomorrow 14:00 Asia/Tokyo');
  await expect(page.locator(main)).toHaveText('<t:1798261200:F>', { timeout: 15000 });
  await expect(page.locator('.dts-notes')).toContainText('In Asia/Tokyo it is 2026-12-25 now');
});
