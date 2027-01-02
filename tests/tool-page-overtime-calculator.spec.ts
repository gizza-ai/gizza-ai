import { test, expect, fillLarge } from './fixtures';

const url = '/tools/overtime-calculator/';
const out = '#tool-output';
const link = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;

// 29 CFR 778.110(a): 46 hours at $12 is $588.
test('overtime-calculator: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-hours', 'Mon-Thu 9, Fri 10');
  await page.fill('#in-rate', '$12');
  await expect(result).toContainText('Pay: $588.00', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      '46:00 worked: 40:00 regular, 6:00 overtime. Pay: $588.00.',
      '',
      'Regular           40:00 (40 h)             $480.00',
      'Overtime x 1.5    6:00 (6 h)               $108.00',
      'Total             46:00 (46 h)             $588.00',
      '',
      'Day    Worked Regular Overtime',
      'Mon      9:00    9:00     0:00',
      'Tue      9:00    9:00     0:00',
      'Wed      9:00    9:00     0:00',
      'Thu      9:00    9:00     0:00',
      'Fri     10:00    4:00     6:00',
      '',
      'Rules: US federal: 1.5 times the rate over 40 hours in the workweek.',
      '',
      'An estimate for one workweek, not legal advice. Employees who are exempt under US law get no overtime. State law can give more, for example for long days: for California choose its rules. Overtime is paid on the regular rate, which includes shift differentials and most bonuses, not only the base wage.',
    ].join('\n'),
  );
});

// DLSE opinion letter 2000.01.19: five days of 10 hours are 10 hours of overtime, not 20.
test('overtime-calculator: California deep link', async ({ page }) => {
  await page.goto(link({ hours: '10, 10, 10, 10, 10', rules: 'california' }));
  await expect(page.locator(out)).toContainText('50:00 worked: 40:00 regular, 10:00 overtime, 0:00 double time.', { timeout: 15000 });
});

// Legal Aid at Work, table for seven long days at $15: 40 h x 15 + 40 h x 22.50 + 18 h x 30.
test('overtime-calculator: seventh consecutive day', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-hours', '14, 14, 14, 14, 14, 14, 14');
  await page.selectOption('#in-rules', 'california');
  await page.fill('#in-rate', '$15');
  await expect(result).toContainText('98:00 worked: 40:00 regular, 40:00 overtime, 18:00 double time. Pay: $2,040.00.', { timeout: 15000 });
  await expect(result).toContainText('Day 7, the last day of the workweek, was paid as the seventh consecutive day');
  await page.selectOption('#in-workweek_start', 'sunday');
  await expect(result).toContainText('Saturday, the last day of the workweek');
});

// 29 CFR 778.602(b): limits of 12 hours a day and 56 a week at $5.20 give 12 hours and $384.80.
test('overtime-calculator: custom limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-daily_overtime_after')).toBeHidden();
  await page.fill('#in-hours', '14, 9, 10, 15, 12, 8, 0');
  await page.selectOption('#in-rules', 'custom');
  await expect(page.locator('#in-daily_overtime_after')).toBeVisible();
  await expect(result).toContainText('Custom rules need at least one limit', { timeout: 15000 });
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-daily_overtime_after', '12');
  await page.fill('#in-weekly_overtime_after', '56');
  await page.fill('#in-rate', '5.20');
  await expect(result).toContainText('56:00 regular, 12:00 overtime. Pay: 384.80.');
  await page.fill('#in-daily_double_time_after', '14');
  await page.fill('#in-overtime_rate', '125%');
  await page.fill('#in-double_time_rate', '3');
  await expect(result).toContainText('56:00 regular, 11:00 overtime, 1:00 double time');
  await expect(result).toContainText('Double time x 3');
  // Filled-in limits stay visible, and a note says that they are not used.
  await page.selectOption('#in-rules', 'us-federal');
  await expect(result).toContainText('Not used, because they are only for custom rules: Daily overtime after');
  await expect(page.locator('#in-daily_overtime_after')).toBeVisible();
});

test('overtime-calculator: schedule, balance and breaks', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-hours', 'Mon 9:30, Tue 6:30, Wed 9, Thu 8:30, Fri 8:30');
  await page.fill('#in-unpaid_break_minutes', '30');
  await page.fill('#in-scheduled', 'Mon-Fri 8');
  await page.fill('#in-opening_balance', '-1:30');
  await expect(result).toContainText('39:30 worked: 39:30 regular, 0:00 overtime. Flex-time balance: -2:00.', { timeout: 15000 });
  await expect(result).toContainText('Over schedule       1:30 (sum of the days)');
  await expect(result).toContainText('Undertime           2:00 (sum of the days)');
  await expect(result).toContainText('30 minutes of unpaid break were subtracted');
});

test('overtime-calculator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [hours, message] of [
    ['7.30, 8', 'Write 7:30 for 7 hours 30 minutes, or 7.30h for decimal hours (7:18)'],
    ['7,5', 'For 2 days put a space after each comma'],
    ['7,5, 8, 8', 'the commas are not clear'],
    ['8,, 8', 'has an empty entry'],
    ['9:00-17:30', 'not start and end times'],
    ['45, 35', 'may not be averaged over two or more weeks'],
    ['T 8', 'can be two days'],
    ['Mon 4, Mon 4', 'two values for Monday'],
  ]) {
    await page.fill('#in-hours', hours);
    await expect(result).toContainText(message, { timeout: 15000 });
    await expect(result).toContainText('Hours worked');
    await expect(result).toHaveClass(/error/);
  }
  await page.fill('#in-hours', '7.50, 8');
  await expect(result).toContainText('7.50 was read as decimal hours, 7:30');
  await expect(result).not.toHaveClass(/error/);
  await page.selectOption('#in-rules', 'california');
  await page.fill('#in-hours', '46');
  await expect(result).toContainText('these rules have a daily limit');
  await page.fill('#in-hours', '8');
  await page.fill('#in-rate', '1,500');
  await expect(result).toContainText('Write 1500 or 1.500');
});

test('overtime-calculator: length limit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-hours', '8' + ' '.repeat(999));
  await expect(result).toContainText('8:00 worked', { timeout: 15000 });
  await fillLarge(page, '#in-hours', '8' + ' '.repeat(1000));
  await expect(result).toContainText('at most 1000 characters');
});

test('overtime-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Federal, 46 hours at $12', 'Pay: $588.00.'],
    ['California, long days', '39:30 regular, 6:00 overtime, 1:00 double time. Pay: $1,010.00.'],
    ['California, seven days', '36:00 regular, 8:00 overtime, 2:00 double time. Pay: $1,040.00.'],
    ['Flex-time balance', 'Flex-time balance: -2:00.'],
    ['Custom: over 12 a day or 40 a week', '40:00 regular, 8:00 overtime.'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});

// The sample link that the page itself shows, with every field filled in.
test('overtime-calculator: documented link', async ({ page }) => {
  await page.goto(
    link({ hours: 'Mon 8, Tue 10, Wed 8:30, Thu 7.5, Fri 9', rules: 'us-federal', daily_overtime_after: '8', daily_double_time_after: '12', weekly_overtime_after: '40', overtime_rate: '1.5', double_time_rate: '2', rate: '$25', unpaid_break_minutes: '30', scheduled: 'Mon-Fri 8', opening_balance: '-1:30', workweek_start: 'first-listed' }),
  );
  const result = page.locator(out);
  await expect(result).toContainText('40:30 worked: 40:00 regular, 0:30 overtime. Pay: $1,018.75. Flex-time balance: -1:00.', { timeout: 15000 });
  await expect(result).not.toHaveClass(/error/);
});
