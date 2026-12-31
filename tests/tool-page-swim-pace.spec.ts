import { test, expect } from './fixtures';

const url = '/tools/swim-pace/';
const out = '#tool-output';

// getfitcraft.com: 1000 yd in 20:00 is 2:00 per 100 yd, 2:11 per 100 m and 30 s per 25 yd length;
// at 2:00 per 100 yd, 1650 yd takes 33:00 and 1760 yd 35:12.
test('swim-pace: exact text for 1000 yd', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-distance', '1000 yd');
  await page.selectOption('#in-pool', '25yd');
  await page.selectOption('#in-splits', '200');
  await page.fill('#in-time', '20:00');
  const result = page.locator(out);
  await expect(result).toContainText('Pace: 2:00 per 100 yd', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Pace: 2:00 per 100 yd = 2:11.2 per 100 m\nTime: 20:00\nDistance: 1000 yd = 914.4 m = 40 lengths\n' +
      'Per 25 yd length: 0:30\nSpeed: 0.76 m/s = 2.74 km/h = 1.7 mph\n\n' +
      'Metres and yards are converted by distance only; the effect of more or fewer turns is not included.\n\n' +
      'Even splits, 4:00 per 200 yd:\n200 yd    4:00\n400 yd    8:00\n600 yd   12:00\n800 yd   16:00\n1000 yd  20:00\n\n' +
      'The same pace over other distances (not a race prediction):\n' +
      '100 yd             2:00\n200 yd             4:00\n500 yd            10:00\n1000 yd           20:00\n' +
      '1650 yd           33:00\n1 mi (1760 yd)    35:12\n1.2 mi          42:14.4\n2.4 mi          1:24:29',
  );
});

// usms.org: 5:05 and 2:25 for 400 and 200 yards give 1:20 per 100 yards.
test('swim-pace: critical swim speed from a deep link', async ({ page }) => {
  await page.goto(`${url}?time_400=5:05&time_200=2:25&pool=25yd`);
  const result = page.locator(out);
  await expect(result).toContainText('Critical swim speed (CSS) pace: 1:20 per 100 yd', { timeout: 15000 });
  await expect(result).toContainText('Per 25 yd length: 0:20');
  await expect(result).not.toContainText('Note:');
});

test('swim-pace: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool swim-pace 'pace=1:40/100m'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Pace: 1:40 per 100 m = 1:31.4 per 100 yd', { timeout: 15000 });
});

// usms.org pace chart: 1650 at 1:30 is 24:45. CSS: (400 - 190) / 2 = 105 s. 90 / 0.9144 = 98.4 s.
test('swim-pace: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['400 m in 6:40', 'Pace: 1:40 per 100 m'],
    ['1650 yd at 1:30', 'Time: 24:45'],
    ['Critical swim speed', '(CSS) pace: 1:45 per 100 m'],
    ['Convert 1:30 per 100 yd', 'Pace: 1:30 per 100 yd = 1:38.4 per 100 m'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('swim-pace: trials that do not fit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.selectOption('#in-pool', '50m');
  for (const [t400, t200, message] of [
    ['6:10', '3:10', 'Note: The trials do not fit together'],
    ['3:10', '6:40', 'Check that they are not swapped'],
    ['10:00', '1:50', 'more than 2.5 times'],
    ['6:40', '', 'Also enter the 200 time'],
    ['6:40:50', '3:10', 'write 6:40.50'],
  ]) {
    await page.fill('#in-time_400', t400);
    await page.fill('#in-time_200', t200);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
});

test('swim-pace: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [distance, time, pace, message] of [
    ['400', '6:40', '', 'Write 400 m or 400 yd'],
    ['3.8 km', '1:05', '', 'was read as 1 h 5 min'],
    ['100 m', '1.05', '', 'Write 1:05 for 1 min 5 s'],
    ['100 m', '1:05:32', '', 'write 1:05.32'],
    ['', '1:05', '1:40/100m', 'Write 0:01:05 or 1:05:00'],
    ['mile', '30:00', '', 'Write 1650 yd, 1500 m or 1 mi'],
    ['64 laps', '30:00', '', 'A lap can be one length'],
    ['', '', '1:40', 'Write 1:40/100m or 1:40/100yd'],
    ['1650 yd', '', '1:30', 'was read as 1:30 per 100 yd'],
    ['1,500 m', '', '1:40/100m', 'was read as 1500 m'],
    ['400 m', '6:40', '1:45/100m', 'takes 7:00, not 6:40'],
    ['400 m', '', '', 'Also enter the time'],
  ]) {
    await page.fill('#in-distance', distance);
    await page.fill('#in-time', time);
    await page.fill('#in-pace', pace);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
});

test('swim-pace: every pool and split option', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-distance', '2000 m');
  await page.fill('#in-pace', '1:40/100m');
  const result = page.locator(out);
  for (const [pool, text] of [
    ['50m', '2000 m = 2187.23 yd = 40 lengths'],
    ['25m', '= 80 lengths'],
    ['25yd', '87 lengths are 2175 yd and 88 lengths are 2200 yd'],
    ['none', 'Distance: 2000 m = 2187.23 yd'],
  ]) {
    await page.selectOption('#in-pool', pool);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.selectOption('#in-splits', 'length');
  await expect(result).toContainText('Choose the pool to list splits per length');
  await page.selectOption('#in-pool', '25m');
  await expect(result).toContainText('Even splits, 0:25 per 25 m:');
  for (const [option, text] of [
    ['50', '0:50 per 50 m'],
    ['100', '1:40 per 100 m'],
    ['200', '3:20 per 200 m'],
    ['400', '6:40 per 400 m'],
    ['500', '8:20 per 500 m'],
    ['1000', '16:40 per 1000 m'],
    ['auto', '1:40 per 100 m'],
  ]) {
    await page.selectOption('#in-splits', option);
    await expect(result).toContainText(`Even splits, ${text}:`, { timeout: 15000 });
  }
  await page.selectOption('#in-splits', 'none');
  await expect(result).not.toContainText('Even splits');
});

test('swim-pace: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-pace', '1:40/100m');
  await page.selectOption('#in-pool', '25m');
  await page.selectOption('#in-splits', 'length');
  await page.fill('#in-distance', '12501 m');
  await expect(result).toContainText('501 splits; the limit is 500', { timeout: 15000 });
  await page.fill('#in-distance', '12500 m');
  await expect(result).toContainText('Time: 3:28:20');
  await page.fill('#in-distance', 'x'.repeat(101));
  await expect(result).toContainText('at most 100 characters');
});
