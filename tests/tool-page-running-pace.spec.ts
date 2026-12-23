import { test, expect } from './fixtures';

const url = '/tools/running-pace/';
const out = '#tool-output';

// marathonhandbook.com pace chart: 4:00:00 is 5:41 per km and 9:09 per mile,
// with 10K 56:53, 20K 1:53:45, half 2:00:00, 30K 2:50:38 and 40K 3:47:31.
test('running-pace: exact text for a marathon', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-distance', 'marathon');
  await page.selectOption('#in-splits', '10km');
  await page.fill('#in-time', '4:00:00');
  const result = page.locator(out);
  await expect(result).toContainText('Pace: 5:41 per km', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Pace: 5:41 per km = 9:09 per mile\nTime: 4:00:00\nDistance: 42.195 km = 26.2188 mi\n' +
      'Speed: 10.55 km/h = 6.55 mph = 2.93 m/s\n400 m lap: 2:16.5\n\n' +
      'Note: The pace is rounded to whole seconds. At exactly 5:41 per km the time would be 3:59:48.\n\n' +
      'Even splits, 56:53 per 10 km:\n' +
      '10 km        56:53\n20 km      1:53:45\n30 km      2:50:38\n40 km      3:47:31\n42.195 km  4:00:00\n\n' +
      'The same pace over other distances (not a race prediction):\n' +
      '1 km              5:41\n1 mile            9:09\n5K               28:26\n10K              56:53\n' +
      'Half marathon  2:00:00\nMarathon       4:00:00',
  );
});

// strava.com pace table: a half marathon at 12:00 per mile takes 2:37:19.
test('running-pace: deep link', async ({ page }) => {
  await page.goto(`${url}?distance=half%20marathon&pace=${encodeURIComponent('12:00/mi')}&splits=5mi`);
  const result = page.locator(out);
  await expect(result).toContainText('Time: 2:37:19', { timeout: 15000 });
  await expect(result).toContainText('Even splits, 1:00:00 per 5 mi');
});

test('running-pace: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText("gizza tool running-pace 'pace=5:00/km'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Pace: 5:00 per km = 8:03 per mile', { timeout: 15000 });
});

// 8:00 × 6.213712 mi = 49:43; 45 min ÷ 5.5 min per km = 8.1818 km.
test('running-pace: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['4-hour marathon', 'Pace: 5:41 per km = 9:09 per mile'],
    ['10K at 8:00 per mile', 'Time: 49:43'],
    ['How far in 45 minutes?', 'Distance: 8.1818 km'],
    ['Convert 5:00 min/km', 'Pace: 5:00 per km = 8:03 per mile'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('running-pace: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [distance, time, pace, message] of [
    ['10', '50:00', '', 'Write 10 km or 10 mi'],
    ['marathon', '3:45', '', 'was read as 3 h 45 min'],
    ['', '3:45', '5:00/km', 'Write 0:03:45 or 3:45:00'],
    ['3,100 miles', '', '5:00/km', 'could be 3.1 mi or 3100 mi'],
    ['42,195 km', '', '5:00/km', 'was read as 42.195 km'],
    ['10M', '1:10:00', '', 'could be miles or metres'],
    ['10 km', '', '5:00', 'Write 5:00/km or 5:00/mi'],
    ['10 km', '', '5.30 min/km', 'could be 5:30 or 5:18'],
    ['10 km', '50:00', '5:10/km', 'takes 51:40, not 50:00. Leave out the one you want to calculate'],
    ['10 km', '', '', 'Also enter the time'],
  ]) {
    await page.fill('#in-distance', distance);
    await page.fill('#in-time', time);
    await page.fill('#in-pace', pace);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
});

test('running-pace: every split option', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-distance', '20 km');
  await page.fill('#in-pace', '5:00/km');
  const result = page.locator(out);
  for (const [option, text] of [
    ['200m', '1:00 per 200 m'],
    ['400m', '2:00 per 400 m'],
    ['800m', '4:00 per 800 m'],
    ['1km', '5:00 per 1 km'],
    ['5km', '25:00 per 5 km'],
    ['10km', '50:00 per 10 km'],
    ['1mi', '8:02.8 per 1 mi'],
    ['5mi', '40:14 per 5 mi'],
    ['auto', '5:00 per 1 km'],
  ]) {
    await page.selectOption('#in-splits', option);
    await expect(result).toContainText(`Even splits, ${text}:`, { timeout: 15000 });
  }
  await page.selectOption('#in-splits', 'none');
  await expect(result).not.toContainText('Even splits');
  await expect(result).toContainText('Time: 1:40:00');
});

test('running-pace: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-pace', '5:00/km');
  await page.selectOption('#in-splits', '200m');
  await page.fill('#in-distance', '100.1 km');
  await expect(result).toContainText('501 splits; the limit is 500', { timeout: 15000 });
  await page.fill('#in-distance', '100 km');
  await expect(result).toContainText('Time: 8:20:00');
  await page.fill('#in-distance', 'x'.repeat(101));
  await expect(result).toContainText('at most 100 characters');
});
