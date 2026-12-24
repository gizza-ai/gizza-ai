import { test, expect } from './fixtures';

const tool = '/tools/date-add-subtract/';

async function runWasm(
  page: import('@playwright/test').Page,
  params: Partial<Record<string, string>> = {},
) {
  const p = {
    date: '2026-06-19',
    operation: 'add',
    years: '',
    months: '',
    weeks: '',
    days: '90',
    hours: '',
    minutes: '',
    seconds: '',
    skip_weekends: 'false',
    weekend_days: 'sat-sun',
    holidays: '',
    ...params,
  };
  return await page.evaluate(async (args) => {
    const mod = await import('/tools/date-add-subtract/gizza_ai_date_add_subtract_web.js');
    await mod.default('/tools/date-add-subtract/gizza_ai_date_add_subtract_web_bg.wasm');
    return mod.run(
      args.date,
      args.operation,
      args.years,
      args.months,
      args.weeks,
      args.days,
      args.hours,
      args.minutes,
      args.seconds,
      args.skip_weekends,
      args.weekend_days,
      args.holidays,
    );
  }, p);
}

test('date-add-subtract page renders a 90-day date shift', async ({ page }) => {
  await page.goto(tool);
  await page.fill('#in-date', '2026-06-19');
  await page.fill('#in-days', '90');

  const output = page.locator('#tool-output');
  await expect(output).toContainText('"result": "2026-09-17"', { timeout: 20_000 });
  await expect(output).toContainText('"weekday": "Thursday"');
  await expect(output).toContainText('90 days after 2026-06-19 is Thursday, 17 September 2026');
});

test('date-add-subtract deep link can prefill subtract and weekend options', async ({ page }) => {
  const qs = new URLSearchParams({
    date: '2026-09-17',
    operation: 'subtract',
    years: '0',
    months: '0',
    weeks: '0',
    days: '90',
    hours: '0',
    minutes: '0',
    seconds: '0',
    skip_weekends: 'true',
    weekend_days: 'fri-sat',
    holidays: '2026-07-03',
  });
  await page.goto(`${tool}?${qs.toString()}`);

  await expect(page.locator('#in-date')).toHaveValue('2026-09-17', { timeout: 15_000 });
  await expect(page.locator('#in-operation')).toHaveValue('subtract');
  await expect(page.locator('#in-days')).toHaveValue('90');
  await expect(page.locator('#in-skip_weekends')).toBeChecked();
  await expect(page.locator('#in-weekend_days')).toHaveValue('fri-sat');
  await expect(page.locator('#in-holidays')).toHaveValue('2026-07-03');

  const output = page.locator('#tool-output');
  await expect(output).toContainText('"business_day_mode": true', { timeout: 20_000 });
  await expect(output).toContainText('"operation": "subtract"');
});

test('date-add-subtract wasm covers enum choices, business days, caps, and date forms', async ({ page }) => {
  await page.goto(tool);
  await page.waitForSelector('#in-date');

  const add = JSON.parse(await runWasm(page));
  expect(add.result).toBe('2026-09-17');
  expect(add.weekday).toBe('Thursday');

  const subtract = JSON.parse(await runWasm(page, { date: '2026-09-17', operation: 'subtract' }));
  expect(subtract.result).toBe('2026-06-19');
  expect(subtract.calendar_days_moved).toBe(-90);

  const business = JSON.parse(await runWasm(page, { days: '1', skip_weekends: 'true' }));
  expect(business.result).toBe('2026-06-22');
  expect(business.business_day_mode).toBe(true);
  expect(business.skipped_days).toBe(2);

  const gulfWeekend = JSON.parse(
    await runWasm(page, { date: '2026-06-18', days: '1', skip_weekends: 'true', weekend_days: 'fri-sat' }),
  );
  expect(gulfWeekend.result).toBe('2026-06-21');

  const altDate = JSON.parse(await runWasm(page, { date: 'June 19, 2026', days: '1' }));
  expect(altDate.input).toBe('2026-06-19');
  expect(altDate.result).toBe('2026-06-20');

  const cap = JSON.parse(await runWasm(page, { years: '10000', days: '0' }));
  expect(cap.result).toBe('+12026-06-19');

  await expect(runWasm(page, { days: '1.5' })).rejects.toThrow(/days must be a whole number/);
  await expect(runWasm(page, { days: '200001', skip_weekends: 'true' })).rejects.toThrow(
    /business-day mode supports at most/,
  );
});

test('date-add-subtract refuses short years instead of reading them as 1-99 AD', async ({ page }) => {
  await page.goto(tool);
  await page.waitForSelector('#in-date');
  for (const date of ['12/25/24', '1/2/24', '25.12.24', '24-01-15', 'Dec 2024']) {
    await expect(runWasm(page, { date, days: '1' })).rejects.toThrow(/four-digit year/);
  }
  await expect(runWasm(page, { days: '1', holidays: '1/1/24' })).rejects.toThrow(/holiday list.*four-digit year/);
});

test('date-add-subtract reports weekend, offset, roll and direction correctly', async ({ page }) => {
  await page.goto(tool);
  await page.waitForSelector('#in-date');
  const run = async (params: Record<string, string>) => JSON.parse(await runWasm(page, { days: '', ...params }));

  // Weekdays from a calendar: 2024-01-01 was a Monday, 2024-06-02 a Sunday.
  const gulf = await run({ date: '2024-06-01', days: '1', skip_weekends: 'true', weekend_days: 'fri-sat' });
  expect(gulf.result).toBe('2024-06-02');
  expect(gulf.is_weekend).toBe(false);

  // 11:00 at +02:00 is 09:00 UTC (`date -ud 2024-01-15T09:00Z +%s`).
  const offset = await run({ date: '2024-01-15T10:00:00+02:00', hours: '1' });
  expect(offset.result).toBe('2024-01-15T11:00:00');
  expect(offset.result_unix).toBe(1705309200);

  const week = await run({ date: '2024-01-01', weeks: '1', skip_weekends: 'true' });
  expect(week.summary).toBe('7 business days after 2024-01-01 is Wednesday, 10 January 2024');

  const rolled = await run({ date: '2024-01-06', skip_weekends: 'true' });
  expect(rolled.summary).toContain('is not a working day; the next working day is Monday, 8 January 2024');

  const back = await run({ date: '2026-06-30', operation: 'subtract', months: '1', skip_weekends: 'true' });
  expect(back.result).toBe('2026-05-29');

  const reversed = await run({ date: '2024-01-15', operation: 'subtract', days: '-3' });
  expect(reversed.summary).toBe('3 days after 2024-01-15 is Thursday, 18 January 2024');
});

test('date-add-subtract rolls back to the previous working day when subtracting', async ({ page }) => {
  await page.goto(tool);
  // 2026-06-20 is a Saturday (Python datetime), so the working day before it is Friday the 19th.
  await page.fill('#in-date', '2026-06-20');
  await page.selectOption('#in-operation', 'subtract');
  await page.check('#in-skip_weekends');
  const output = page.locator('#tool-output');
  await expect(output).toContainText('the previous working day is Friday, 19 June 2026', { timeout: 20_000 });

  const run = async (params: Record<string, string>) =>
    JSON.parse(await runWasm(page, { date: '2026-06-20', operation: 'subtract', days: '', ...params }));
  expect((await run({ hours: '5', skip_weekends: 'true' })).result).toBe('2026-06-18T19:00:00');
  expect((await run({ date: '2026-06-20T10:00', minutes: '30', skip_weekends: 'true' })).result).toBe(
    '2026-06-19T09:30:00',
  );
  expect((await run({ holidays: '2026-06-20' })).result).toBe('2026-06-19');
  expect((await run({ date: '0001-01-01', days: '1' })).iso_week).toBe('0000-W52');
});

test('date-add-subtract reads common date spellings and explains slash dates', async ({ page }) => {
  await page.goto(tool);
  await page.waitForSelector('#in-date');
  for (const [date, want] of [
    ['Sept 5 2025', '2025-09-05'],
    ['5th March 2025', '2025-03-05'],
    ['Wednesday, 5 March 2025', '2025-03-05'],
    ['19 June, 2026', '2026-06-19'],
    ['20250105', '2025-01-05'],
    ['06/19/2026 10:30', '2026-06-19T10:30:00'],
    ['2026-06-19T08:30Z', '2026-06-19T08:30:00'],
    ['2025-01-05 2:30 PM', '2025-01-05T14:30:00'],
  ]) {
    expect(JSON.parse(await runWasm(page, { date, days: '' })).input).toBe(want);
  }
  await expect(runWasm(page, { date: '13/04/2025' })).rejects.toThrow(/MM\/DD\/YYYY.*13\.04\.2025 or 2025-04-13/);
  await expect(runWasm(page, { date: 'Monday, 5 March 2025' })).rejects.toThrow(/is a Wednesday, not a Monday/);
  await expect(runWasm(page, { date: '2025-01-05T14:30:60' })).rejects.toThrow(/seconds from 00 to 59/);
});

test('date-add-subtract reads now as the current time, not midnight', async ({ page }) => {
  // The fixtures share one browser context, so the time zone is set for this test only.
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setTimezoneOverride', { timezoneId: 'Pacific/Auckland' });
  try {
    await page.goto(tool);
    await page.waitForSelector('#in-date');
    // 14:12 UTC on 24 December 2026 is 03:12 on the 25th in Auckland (UTC+13). Gone on the next load.
    await page.evaluate(() => {
      const RealDate = Date;
      globalThis.Date = class extends RealDate {
        constructor() {
          super('2026-12-24T14:12:00Z');
        }
      } as DateConstructor;
    });
    const run = async (params: Record<string, string>) =>
      JSON.parse(await runWasm(page, { date: 'now', days: '', ...params }));

    const later = await run({ hours: '3', minutes: '30' });
    expect(later.input).toBe('2026-12-25T03:12:00');
    expect(later.result).toBe('2026-12-25T06:42:00');
    expect(later.result_unix).toBe(1798134120); // date -ud '2026-12-24 17:42' +%s

    expect((await run({ days: '30' })).result).toBe('2027-01-24');
    expect((await run({ date: 'today', hours: '3' })).result).toBe('2026-12-25T03:00:00');
  } finally {
    await cdp.send('Emulation.setTimezoneOverride', { timezoneId: '' });
    await cdp.detach();
  }
});

test('date-add-subtract errors say what to write instead', async ({ page }) => {
  await page.goto(tool);
  await page.waitForSelector('#in-date');
  await expect(runWasm(page, { holidays: 'July 4, 2026' })).rejects.toThrow(
    /commas separate entries.*4 July 2026 or 2026-07-04/,
  );
  await expect(runWasm(page, { holidays: '2025-01-06T10:00' })).rejects.toThrow(/whole days — write 2025-01-06/);
  await expect(runWasm(page, { date: '25-12-2026' })).rejects.toThrow(/YYYY-MM-DD; write 2026-12-25/);
  await expect(runWasm(page, { date: '1-Jan-2025' })).rejects.toThrow(/1 January 2025/);
  await expect(runWasm(page, { date: '2026-06-19 8pm' })).rejects.toThrow(/write 8:00 PM/);

  const bc = JSON.parse(await runWasm(page, { date: '2025-01-03', operation: 'subtract', days: '', years: '3000' }));
  expect(bc.result).toBe('-0975-01-03');
  expect(bc.result_long).toBe('Monday, 3 January 976 BC');
});
