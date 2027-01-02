import { test, expect } from './fixtures';

const url = '/tools/raid-calculator/';
const out = '#tool-output';

// 6 × 4 TB in RAID 6: (6 − 2) × 4 TB = 16 TB; 16e12 ÷ 1024⁴ = 14.55 TiB.
test('raid-calculator: one level', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-disks', '6x4TB');
  await page.selectOption('#in-level', '6');
  await expect(page.locator('#tool-output .raid-answer')).toHaveText('Usable capacity: 16 TB = 14.55 TiB', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(0, 8)).toEqual([
    'Usable capacity: 16 TB = 14.55 TiB',
    '',
    'Layout: RAID 6 with 6 disks of 4 TB (valid)',
    'Disks that may fail: any 2 disks',
    'Raw capacity: 24 TB = 21.83 TiB',
    'Parity: 8 TB = 7.28 TiB',
    'Usable part: 66.7% of raw',
    'Calculation: (6 − 2) × 4 TB = 16 TB = 14.55 TiB',
  ]);
  await page.selectOption('#in-level', '10');
  await expect(page.locator(out)).toContainText('Usable capacity: 12 TB = 10.91 TiB');
  await expect(page.locator(out)).toContainText('any 1 disk, and at best 3 (one in each pair)');
});

test('raid-calculator: comparison of mixed disks, one per line', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-disks', '4 TB\n4 TB\n8 TB');
  await expect(page.locator(out)).toContainText('RAID levels for 2 disks of 4 TB and 1 disk of 8 TB', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('RAID 5: 8 TB = 7.28 TiB');
  await expect(page.locator(out)).toContainText('RAID 6: not possible, needs at least 4 disks; there are 3.');
});

test('raid-calculator: link with groups', async ({ page }) => {
  await page.goto(`${url}?disks=8x4TB&level=50&groups=2`);
  await expect(page.locator(out)).toContainText('Usable capacity: 24 TB = 21.83 TiB', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('in 2 groups of 4 (valid)');
  await page.goto(`${url}?disks=8x4TB&level=60&groups=2`);
  await expect(page.locator(out)).toContainText('Usable capacity: 16 TB = 14.55 TiB', { timeout: 15000 });
});

test('raid-calculator: errors say what to change', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-disks', '6x4');
  await expect(body).toContainText('Disks: "6x4" has no unit. Add it: "6x4TB" is 6 disks of 4 TB.', { timeout: 15000 });
  await page.fill('#in-disks', '5x4TB');
  await page.selectOption('#in-level', '10');
  await expect(body).toContainText('RAID 10 needs an even number of disks for its mirrored pairs; there are 5. Use 4 or 6.');
  await page.selectOption('#in-level', '50');
  await page.fill('#in-disks', '8x4TB');
  await page.fill('#in-groups', '2 groups');
  await expect(body).toContainText('Number of groups: "2 groups" is not a whole number.');
});
