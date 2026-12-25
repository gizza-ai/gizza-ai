import { test, expect } from './fixtures';

const url = '/tools/sunrise-sunset/';
const out = '#tool-output';

// US Naval Observatory for 51.5 N, 0.13 W: civil twilight 03:55 to 22:09, sunrise 04:43, noon
// 13:02, sunset 21:21. NOAA Solar Calculator: sunset 21:22, directions 48.9 and 311.1 degrees,
// height at noon 61.9 degrees.
test('sunrise-sunset: London on the longest day', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-latitude', '51.5');
  await page.fill('#in-date', '2026-06-21');
  await page.fill('#in-time_zone', 'Europe/London');
  await expect(result).toBeEmpty();
  await page.fill('#in-longitude', '-0.13');
  await expect(result).toContainText('Sunrise: 04:43', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Sunrise: 04:43, in the NE (49°)',
      'Sunset: 21:22, in the NW (311°)',
      'Day length: 16 h 39 min',
      'Solar noon: 13:02, the Sun is 61.9° above the horizon',
      '',
      'Date: Sunday 2026-06-21',
      'Place: 51.5° N, 0.13° W',
      'Times are in Europe/London (UTC+01:00)',
      '',
      'Civil twilight:        starts 03:55, ends 22:09',
      'Nautical twilight:     starts 02:41, ends 23:24',
      'Astronomical twilight: all night (the Sun never gets 18° below the horizon)',
    ].join('\n'),
  );
});

test('sunrise-sunset: opens with today in the time zone of the device', async ({ page }) => {
  await page.goto(url);
  const { today, zone } = await page.evaluate(() => {
    const d = new Date();
    const pad = (n: number) => String(n).padStart(2, '0');
    return {
      today: `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`,
      zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    };
  });
  await expect(page.locator('#in-date')).toHaveValue(today);
  await expect(page.locator('#in-time_zone')).toHaveValue(zone);
  await expect(page.locator(out)).toBeEmpty();
});

// USNO, Tromsø 2026: no sunrise from 28 November; civil twilight on 21 December 09:31 to 13:53.
test('sunrise-sunset: polar night, midnight sun and the days between', async ({ page }) => {
  const result = page.locator(out);
  await page.goto(`${url}?latitude=69.65&longitude=18.96&date=2026-12-21&time_zone=%2B01:00`);
  await expect(result).toContainText('below the horizon all day (polar night): no sunrise or sunset', { timeout: 15000 });
  await expect(result).toContainText('Day length: 0 h 00 min');
  await expect(result).toContainText('starts 09:31, ends 13:53');
  await page.fill('#in-date', '2026-06-21');
  await expect(result).toContainText('up all day (midnight sun)');
  await expect(result).toContainText('Day length: 24 h 00 min');
  await page.fill('#in-date', '2026-07-24');
  await page.fill('#in-days', '3');
  await expect(result).toContainText('Sat 2026-07-25  none     23:3');
  expect(await result.textContent()).toMatch(/Fri 2026-07-24 {2}up all day {7}24:00\nSat 2026-07-25 {2}none/);
});

test('sunrise-sunset: time zones, days and errors', async ({ page }) => {
  await page.goto(`${url}?latitude=40.71&longitude=-74.01&date=2026-01-01&time_zone=America/New_York`);
  const result = page.locator(out);
  // USNO: 07:20 and 16:40; NOAA Solar Calculator: 16:39.
  await expect(result).toContainText('Sunrise: 07:20', { timeout: 15000 });
  await expect(result).toContainText('Sunset: 16:39');
  for (const [name, value, text] of [
    ['time_zone', '', 'all times are in UTC'],
    ['time_zone', 'EST', 'is an abbreviation'],
    ['time_zone', '5', 'The sign is missing'],
    ['time_zone', '-05:00', 'Times are in UTC-05:00'],
    ['days', '366', 'Fri 2027-01-01'],
    ['days', '367', 'from 1 to 366'],
    ['days', '', 'Sunrise: 07:20'],
    ['longitude', '74.01', '10 hours away from the solar time'],
    ['longitude', '74.01 W', 'Place: 40.71° N, 74.01° W'],
    ['latitude', '151.2', 'from -90 to 90'],
    ['latitude', 'New York', 'Place names are not looked up'],
    ['latitude', '40,71', 'read as a decimal comma'],
    ['latitude', 'é😀', 'cannot be read'],
  ]) {
    await page.fill(`#in-${name}`, value);
    await expect(result).toContainText(text);
  }
});

test('sunrise-sunset: a pasted pair fills both fields', async ({ page }) => {
  await page.goto(`${url}?date=2026-06-21&time_zone=UTC`);
  const paste = (id: string, text: string) =>
    page.locator(id).evaluate((el, t) => {
      const data = new DataTransfer();
      data.setData('text/plain', t);
      return el.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
    }, text);
  await paste('#in-latitude', '51.5074, -0.1278');
  await expect(page.locator('#in-latitude')).toHaveValue('51.5074');
  await expect(page.locator('#in-longitude')).toHaveValue('-0.1278');
  await expect(page.locator(out)).toContainText('Place: 51.5074° N, 0.1278° W', { timeout: 15000 });
  // One number, or a longitude first, is left to the browser.
  expect(await paste('#in-latitude', '48.85')).toBe(true);
  expect(await paste('#in-latitude', '151.2093, -33.8688')).toBe(true);
});

test('sunrise-sunset: the location of the device', async ({ page }) => {
  await page.addInitScript(() => {
    let calls = 0;
    navigator.geolocation.getCurrentPosition = (ok, fail) => {
      calls += 1;
      if (calls === 1) fail?.({ code: 1 } as GeolocationPositionError);
      else ok({ coords: { latitude: -33.86882, longitude: 151.20929 } } as GeolocationPosition);
    };
  });
  await page.goto(`${url}?date=2026-06-21&time_zone=Australia/Sydney`);
  const button = page.getByRole('button', { name: 'Use my location' });
  await button.click();
  await expect(page.locator('.sun-locate')).toContainText('did not give a location');
  await button.click();
  await expect(page.locator(out)).toContainText('Place: 33.869° S, 151.209° E', { timeout: 15000 });
});

test('sunrise-sunset: links with a date in words', async ({ page }) => {
  const result = page.locator(out);
  const link = `${url}?latitude=0&longitude=0&time_zone=UTC&date=`;
  await page.goto(`${link}${encodeURIComponent('21 June 2026')}`);
  await expect(result).toContainText('Date: Sunday 2026-06-21', { timeout: 15000 });
  await page.goto(`${link}today`);
  await expect(result).toContainText('by the clock of the device', { timeout: 15000 });
  await page.goto(`${link}03/04/2026`);
  await expect(result).toContainText('2026-03-04 (month first) or 2026-04-03 (day first)', { timeout: 15000 });
});

test('sunrise-sunset: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [name, text] of [
    ['London, longest day of 2026', 'Sunrise: 04:43'],
    ['New York, all of 2027', 'Fri 2027-12-31'],
    ['Sydney, first week of 2027', 'Thu 2027-01-07'],
    ['Tromsø, polar night', '(polar night)'],
    ['Tromsø, end of the midnight sun', 'Thu 2026-07-30'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('sunrise-sunset: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toHaveText('gizza tool sunrise-sunset "51.5074" \'longitude=-0.1278\' \'date=2026-06-21\'');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Place: 51.5074° N, 0.1278° W', { timeout: 15000 });
});
