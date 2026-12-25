import { test, expect } from './fixtures';

const url = '/tools/moon-phase/';
const out = '#tool-output';

// Full Moon 2026-01-03 10:03, Last Quarter 01-10 15:48, New Moon 01-18 19:52 UT: US Naval
// Observatory, https://aa.usno.navy.mil/data/MoonPhases. Lit part at noon UT 99.86%: JPL DE440.
test('moon-phase: a date in UTC', async ({ page }) => {
  await page.goto(`${url}?date=2026-01-03&time_zone=UTC&count=3`);
  const result = page.locator(out);
  await expect(result).toContainText('Full Moon, 99.9% illuminated', { timeout: 15000 });
  expect(await result.textContent()).toContain(
    'Next New Moon: Sunday 2026-01-18, 19:52 UTC\nNext Full Moon: Saturday 2026-01-03, 10:03 UTC\n\n' +
      'Next 3 phases:\nFull Moon      Sat 2026-01-03 10:03 UTC\nLast Quarter   Sat 2026-01-10 15:48 UTC\n' +
      'New Moon       Sun 2026-01-18 19:52 UTC\n',
  );
  await expect(page.locator('.moon-figure svg')).toHaveAttribute('aria-label', /99\.9% lit on the left/);
});

test('moon-phase: opens with today in the time zone of the device', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toContainText('% illuminated', { timeout: 15000 });
  const { today, zone } = await page.evaluate(() => {
    const d = new Date();
    const pad = (n: number) => String(n).padStart(2, '0');
    return {
      today: `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`,
      zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    };
  });
  await expect(page.locator('#in-date')).toHaveValue(today);
  await expect(result).toContainText(`${today}, 12:00 UTC`);
  await expect(result).toContainText(`time zone ${zone}`);
  await expect(page.locator('.moon-figure')).toBeVisible();
});

// USNO: 2026-02-01 22:09 UT.
test('moon-phase: the date of a phase follows the time zone', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-date', '2026-02-01');
  for (const [zone, text] of [
    ['UTC', 'Next Full Moon: Sunday 2026-02-01, 22:09 UTC'],
    ['America/New_York', 'Next Full Moon: Sunday 2026-02-01, 17:09 UTC-05:00'],
    ['Asia/Kolkata', 'Next Full Moon: Monday 2026-02-02, 03:39 UTC+05:30'],
    ['-10:00', 'Next Full Moon: Sunday 2026-02-01, 12:09 UTC-10:00'],
    ['', 'so UTC is used'],
    ['EST', 'is an abbreviation'],
    ['paris', 'Did you mean Europe/Paris?'],
    ['5', 'The sign is missing'],
  ]) {
    await page.fill('#in-time_zone', zone);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await expect(page.locator('.moon-figure')).toBeHidden();
});

test('moon-phase: time, list and count', async ({ page }) => {
  await page.goto(`${url}?date=2026-01-03&time_zone=UTC`);
  const result = page.locator(out);
  await expect(result).toContainText('Next Full Moon: Saturday 2026-01-03', { timeout: 15000 });
  await page.fill('#in-time', '10:30');
  await expect(result).toContainText('Next Full Moon: Sunday 2026-02-01');
  await page.fill('#in-time', '');
  // Dates from the USNO table for 2026.
  for (const [value, text] of [
    ['new', 'Next 4 dates of the New Moon:\nNew Moon       Sun 2026-01-18'],
    ['first_quarter', 'Next 4 dates of the First Quarter:\nFirst Quarter  Mon 2026-01-26'],
    ['full', 'Next 4 dates of the Full Moon:\nFull Moon      Sat 2026-01-03'],
    ['last_quarter', 'Next 4 dates of the Last Quarter:\nLast Quarter   Sat 2026-01-10'],
    ['all', 'Next 4 phases:'],
  ]) {
    await page.selectOption('#in-list', value);
    await expect.poll(() => result.textContent()).toContain(text);
  }
  await page.fill('#in-count', '100');
  await expect(result).toContainText('Next 100 phases:');
  await page.fill('#in-count', '101');
  await expect(result).toContainText('from 1 to 100');
  await page.fill('#in-count', '');
  await expect(result).toContainText('Next 4 phases:');
  await page.fill('#in-date', '');
  await expect(result).toBeEmpty();
  await expect(page.locator('.moon-figure')).toBeHidden();
});

test('moon-phase: links with a date in words', async ({ page }) => {
  const result = page.locator(out);
  await page.goto(`${url}?date=${encodeURIComponent('3 January 2026')}&time=10pm&time_zone=UTC`);
  await expect(result).toContainText('For: Saturday 2026-01-03, 22:00 UTC', { timeout: 15000 });
  await page.goto(`${url}?date=now&time_zone=UTC`);
  await expect(result).toContainText('This is the current time', { timeout: 15000 });
  await page.goto(`${url}?date=03/04/2026`);
  await expect(result).toContainText('2026-03-04 (month first) or 2026-04-03 (day first)', { timeout: 15000 });
  await page.goto(`${url}?date=${encodeURIComponent('é😀')}`);
  await expect(result).toContainText('cannot be read', { timeout: 15000 });
});

test('moon-phase: example chips', async ({ page }) => {
  await page.goto(`${url}?time_zone=UTC`);
  const result = page.locator(out);
  for (const [name, text] of [
    // USNO: the last Full Moon of 2027 is on 13 December at 16:09, the last phase on 27 December.
    ['Full Moons of 2027', 'Full Moon      Mon 2027-12-13 16:09 UTC'],
    ['All phases of 2027', 'New Moon       Mon 2027-12-27 20:12 UTC'],
    // USNO: waxing crescent. JPL DE440: 32.98% lit.
    ['Moon landing, 20 July 1969', 'Waxing Crescent, 33.0% illuminated'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect.poll(() => result.textContent(), { timeout: 15000 }).toContain(text);
  }
  await expect(page.locator('.moon-figure svg')).toHaveAttribute('aria-label', /lit on the right/);
});

test('moon-phase: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText('gizza tool moon-phase "2026-01-03"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('For: Saturday 2026-01-03, 22:30 UTC-05:00', { timeout: 15000 });
});
