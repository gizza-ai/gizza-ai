import { test, expect } from './fixtures';

const url = '/tools/sleep-cycle-calc/';
const answer = '#tool-output .sleep-answer';

// Wake at 06:30: 21:15, 22:45 and 00:15 (the order for this tool); 90 and 15 minutes
test('sleep-cycle-calc: bedtimes', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-wake_time', '6:30');
  await expect(page.locator(answer)).toHaveText('To wake up at 06:30 (6:30 AM), be in bed by 21:15 (9:15 PM) or 22:45 (10:45 PM) for 7 hours of sleep or more.', { timeout: 15000 });
  const text = (await page.locator('#tool-output').textContent()) ?? '';
  expect(text.trim().split('\n').slice(2, 15)).toEqual([
    'Be in bed by:',
    '21:15 (9:15 PM), the evening before: 6 cycles, 9 h asleep ✓',
    '22:45 (10:45 PM), the evening before: 5 cycles, 7 h 30 min asleep ✓',
    '00:15 (12:15 AM), the same day, after midnight: 4 cycles, 6 h asleep',
    '01:45 (1:45 AM), the same day, after midnight: 3 cycles, 4 h 30 min asleep',
    '✓ = 7 hours or more',
    '',
    'Counted with 90 min per cycle and 15 min to fall asleep.',
    '',
    'Notes:',
    '- "6:30" has no AM or PM. It was read as a time in the morning, 06:30 (6:30 AM). If you mean 6:30 PM, write it with PM.',
    '',
    expect.stringContaining('These times come from averages, not from facts about you'),
  ]);
});

test('sleep-cycle-calc: a bedtime replaces the wake-up time', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-wake_time', '6:30 AM');
  await page.fill('#in-bedtime', '23:00');
  await expect(page.locator('#in-wake_time')).toHaveValue('');
  await expect(page.locator(answer)).toHaveText('If you go to bed at 23:00 (11:00 PM), wake up at 06:45 (6:45 AM) or 08:15 (8:15 AM) for 7 hours of sleep or more.', { timeout: 15000 });
  await page.fill('#in-cycle_length', '1.5');
  await expect(page.locator('#tool-output')).toContainText('"1.5" was read as 1.5 hours, which is 90 minutes.');
});

test('sleep-cycle-calc: the current time', async ({ page }) => {
  await page.clock.setFixedTime(new Date(2027, 0, 2, 23, 0));
  await page.goto(url);
  await page.fill('#in-wake_time', '6:30 AM');
  await page.click('#sleep-now');
  await expect(page.locator('#in-bedtime')).toHaveValue('11:00 PM');
  await expect(page.locator(answer)).toContainText('wake up at 06:45 (6:45 AM) or 08:15 (8:15 AM)', { timeout: 15000 });
});

// Bedtime + 15 min + n x 90 min. 10:05 and 12:30 are from the review; 00:05 and 11:59 were added by
// hand. Without AM or PM the first was read as the evening and the second refused.
for (const [hour, minute, value, times] of [
  [10, 5, '10:05 AM', ['14:50', '16:20', '17:50', '19:20']],
  [12, 30, '12:30 PM', ['17:15', '18:45', '20:15', '21:45']],
  [11, 59, '11:59 AM', ['16:44', '18:14', '19:44', '21:14']],
  [0, 5, '12:05 AM', ['04:50', '06:20', '07:50', '09:20']],
] as const) {
  test(`sleep-cycle-calc: the current time is ${value}`, async ({ page }) => {
    await page.clock.setFixedTime(new Date(2027, 0, 2, hour, minute));
    await page.goto(url);
    await page.click('#sleep-now');
    await expect(page.locator('#in-bedtime')).toHaveValue(value);
    await expect(page.locator(answer)).toContainText(`(${value}), wake up at`, { timeout: 15000 });
    const text = (await page.locator('#tool-output').textContent()) ?? '';
    expect([...text.matchAll(/^(\d\d:\d\d) \(/gm)].map((m) => m[1])).toEqual(times);
    expect(text).not.toContain('Notes:');
  });
}

test('sleep-cycle-calc: link', async ({ page }) => {
  await page.goto(`${url}?bedtime=11pm&cycle_length=90&fall_asleep=15`);
  await expect(page.locator('#tool-output')).toContainText('05:15 (5:15 AM), the next day: 4 cycles, 6 h asleep', { timeout: 15000 });
});

test('sleep-cycle-calc: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const example = page.locator('.tool-cli-code code').nth(1);
  await expect(example).not.toContainText('bedtime');
  const query = ((await example.textContent()) ?? '').trim().split('?')[1];
  await page.goto(`${url}?${query}`);
  await expect(page.locator(answer)).toContainText('To wake up at 06:30 (6:30 AM), be in bed by 21:15', { timeout: 15000 });
});

test('sleep-cycle-calc: errors say what to change', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-bedtime', '12:30');
  await expect(body).toContainText('Go to bed at: "12:30" can be at night or in the middle of the day. Write 00:30 for the night or 12:30 PM for the day.', { timeout: 15000 });
  await page.fill('#in-bedtime', '12:30 AM');
  await page.fill('#in-cycle_length', '60');
  await expect(body).toContainText('Length of a sleep cycle: "60" is 60 minutes. Use 70 to 120 minutes, such as 90 min.');
});
