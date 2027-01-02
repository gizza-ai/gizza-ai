import { test, expect } from './fixtures';

const url = '/tools/uptime-calculator/';
const out = '#tool-output';

// 0.1% of 30 × 86,400 s = 2,592 s = 43 min 12 s; the year has 365 days.
test('uptime-calculator: availability to downtime', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-value', '99.9%');
  await expect(page.locator('#tool-output .uptime-answer')).toHaveText('99.9% availability allows 43 min 12 s of downtime in a month of 30 days', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(2)).toEqual([
    'Downtime at this availability:',
    'Per day (24 hours): 1 min 26.4 s',
    'Per week (7 days): 10 min 4.8 s',
    'Per month (30 days): 43 min 12 s',
    'Per year (365 days): 8 h 45 min 36 s',
    '',
    'Availability: 99.9%',
    'Unavailability: 0.1%',
    'Calculation: (100% − 99.9%) × 2,592,000 s = 2,592 s',
  ]);
  await page.fill('#in-year_days', '365.25');
  await expect(page.locator(out)).toContainText('Per year (365.25 days): 8 h 45 min 57.6 s');
  await page.fill('#in-value', 'four and a half nines');
  await expect(page.locator(out)).toContainText('"four and a half nines" is read as 99.995%');
});

test('uptime-calculator: downtime to availability', async ({ page }) => {
  await page.goto(url);
  await page.selectOption('#in-mode', 'downtime-to-availability');
  await expect(page.locator('label[for="in-value"]')).toHaveText('Downtime, such as 43m12s, 4h or 90 min');
  await page.fill('#in-value', '4h');
  await expect(page.locator(out)).toContainText('4 h of downtime in a month of 30 days is 99.444444% availability', { timeout: 15000 });
  await page.fill('#in-value', '1:30');
  await expect(page.locator(out)).toContainText('"1:30" is read as hours and minutes');
});

test('uptime-calculator: links for series and parallel', async ({ page }) => {
  await page.goto(`${url}?mode=series&value=99.9%25%3B%2099.95%25`);
  await expect(page.locator(out)).toContainText('2 components in series have 99.85005% availability', { timeout: 15000 });
  await page.goto(`${url}?mode=parallel&value=99%25%0A99%25&period=year`);
  await expect(page.locator(out)).toContainText('2 components in parallel have 99.99% availability: 52 min 33.6 s of downtime in a year of 365 days', { timeout: 15000 });
});

test('uptime-calculator: errors say what to change', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-value', '100.5%');
  await expect(body).toContainText('"100.5%" is above 100. An availability is between 0% and 100%', { timeout: 15000 });
  await page.fill('#in-value', '4h');
  await expect(body).toContainText('"4h" is a time, not an availability. Choose "Availability from a downtime".');
  await page.fill('#in-value', '99.9%');
  await page.fill('#in-month_days', '30 days');
  await expect(body).toContainText('Days in a month: "30 days" is not a number of days from 28 to 31');
});
