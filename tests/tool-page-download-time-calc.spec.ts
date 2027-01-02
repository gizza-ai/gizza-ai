import { test, expect } from './fixtures';

const url = '/tools/download-time-calc/';
const out = '#tool-output';

// 50 GB = 400,000,000,000 bits; ÷ 100,000,000 bit/s = 4000 s. 50 GiB: 4294.97 s.
test('download-time-calc: time from size and speed', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-size', '50 GB');
  await expect(page.locator(out)).toContainText('100 Mbit/s: 1 h 6 min 40 s', { timeout: 15000 });
  await page.fill('#in-speed', '100 Mbit/s');
  await expect(page.locator(out)).toContainText('Transfer time: 1 h 6 min 40 s', { timeout: 15000 });
  await expect(page.locator('#tool-output .transfer-answer')).toHaveText('Transfer time: 1 h 6 min 40 s');
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n')).toEqual([
    'Transfer time: 1 h 6 min 40 s',
    '',
    'Size: 50 GB ≈ 46.5661 GiB = 400 Gbit',
    'Speed: 100 Mbit/s = 12.5 MB/s ≈ 11.9209 MiB/s',
    'Time: 4,000 s = 1 h 6 min 40 s',
    'Calculation: 400,000,000,000 bits ÷ 100,000,000 bit/s = 4,000 s',
    '',
    'Notes',
    '- 1 GB is 1000³ bytes here. Windows counts in GiB (1024³) but writes GB: for a size read in Windows the time is about 1 h 11 min 35 s.',
    '- Real transfers usually take longer: this is the time at full speed, without protocol overhead, slow disks or other traffic.',
  ]);
});

test('download-time-calc: speed and amount, from links', async ({ page }) => {
  await page.goto(`${url}?size=45%20GB&time=1%20h`);
  await expect(page.locator(out)).toContainText('Speed needed: 100 Mbit/s (12.5 MB/s)', { timeout: 15000 });
  await page.goto(`${url}?speed=100%20mbps&time=1:30`);
  await expect(page.locator(out)).toContainText('Amount moved: 67.5 GB (62.8643 GiB)', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('"100 mbps" was read as megabits per second (Mbit/s)');
  await expect(page.locator(out)).toContainText('If it is minutes and seconds (1 min 30 s), the amount is 1.125 GB');
});

test('download-time-calc: errors say what to write', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-speed', '100 Mbit/s');
  await expect(page.locator(out)).toContainText('Fill in one more field', { timeout: 15000 });
  await page.fill('#in-size', '50 GB');
  await page.fill('#in-speed', '100/20');
  await expect(body).toContainText('100 down and 20 up. Enter the one you need', { timeout: 15000 });
  await page.fill('#in-speed', '100');
  await expect(body).toContainText('Speed: "100" has no unit. Write "100 Mbit/s" (internet plans) or "100 MB/s" (file copies).');
  await page.fill('#in-speed', '100 Mbit/s');
  await page.fill('#in-time', '1 h');
  await expect(page.locator(out)).toContainText('It does not fit in 1 h: that needs about 111.111 Mbit/s (13.8889 MB/s).');
});
