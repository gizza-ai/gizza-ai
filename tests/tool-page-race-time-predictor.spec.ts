import { test, expect } from './fixtures';

const url = '/tools/race-time-predictor/';
const out = '#tool-output';

// 10K in 50:00: Riegel 1:50:19 and 3:50:01, Daniels-Gilbert 1:50:52 and 3:49:34, VDOT 40.01.
test('race-time-predictor: both methods, range and pace', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-distance', '10 km');
  await page.fill('#in-time', '50:00');
  await expect(page.locator(out)).toContainText('VDOT: 40.01', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  const lines = text.split('\n');
  expect(lines[0]).toBe(
    'From 10K in 50:00: half marathon 1:50:19 (Riegel) or 1:50:52 (Daniels-Gilbert), marathon 3:50:01 (Riegel) or 3:49:34 (Daniels-Gilbert)',
  );
  expect(lines).toContain('Your race: 10K in 50:00 (50 min)');
  expect(lines).toContain('Pace: 5:00/km, 8:03/mi');
  expect(lines).toContain('Half marathon 1:50:19 1:50:52 1:44:48-2:01:23');
  expect(lines).toContain('Marathon      3:50:01 3:49:34 3:47:16-4:28:17');
  expect(text).toContain('too optimistic for most runners');
});

// 3:45 is hours and minutes for a marathon, minutes and seconds for a mile.
test('race-time-predictor: a link, and how the time is read', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ distance: '26.2 mi', time: '3:45', target: '20 mi', exponent: '1.06' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Your race: Marathon in 3:45:00 (3 h 45 min)', { timeout: 15000 });
  await expect(result).toContainText('Finish time: "3:45" was read as 3 h 45 min, because 3 min 45 s is not possible for marathon.');
  await expect(result).toContainText('Race distance: "26.2 mi" was read as marathon, 42.195 km.');
  await expect(result).toContainText('From marathon in 3:45:00: 20 mi ');
  await page.fill('#in-distance', '1 mile');
  await expect(result).toContainText('Your race: 1 mile in 3:45 (3 min 45 s)', { timeout: 15000 });
});

test('race-time-predictor: example and exponent', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.getByRole('button', { name: '5K in 25:00' }).click();
  // 1500 s × 8.439^1.06 = 14387 s
  await expect(result).toContainText('From 5K in 25:00: marathon 3:59:47 (Riegel)', { timeout: 15000 });
  // Exponent 1 is the same pace: 25:00 × 8.439 = 3:30:59
  await page.fill('#in-exponent', '1');
  await expect(result).toContainText('marathon 3:30:59 (Riegel)', { timeout: 15000 });
  await page.fill('#in-exponent', '');
  await expect(result).toContainText('marathon 3:59:47 (Riegel)', { timeout: 15000 });
  await page.fill('#in-exponent', '2');
  await expect(result).toContainText('Riegel exponent: it must be from 1 to 1.25', { timeout: 15000 });
});

test('race-time-predictor: unclear input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-distance', '10');
  await page.fill('#in-time', '50:00');
  await expect(result).toContainText('Race distance: "10" has no unit. Write 10 km or 10 mi.', { timeout: 15000 });
  await page.fill('#in-distance', '10 km');
  await page.fill('#in-time', '10:00');
  await expect(result).toContainText('10 min would be 60 km/h, faster than any runner', { timeout: 15000 });
});
