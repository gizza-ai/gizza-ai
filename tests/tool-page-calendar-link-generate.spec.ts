import { test, expect } from './fixtures';
import type { Page } from '@playwright/test';

const url = '/tools/calendar-link-generate/';
const out = '#tool-output';
const link = (page: Page, name: string) => page.locator(`${out} a`, { hasText: name });
const deep = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;

// 14:00 in New York on 10 March 2027 is 19:00 UTC (Python zoneinfo). The form of the links is
// that of github.com/InteractionDesignFoundation/add-event-to-calendar-docs.
test('calendar-link-generate: exact links', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('#in-timezone')).not.toHaveValue('');
  await page.fill('#in-title', 'Team meeting');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-start', '2027-03-10T14:00');
  await page.fill('#in-end', '2027-03-10T15:00');
  await page.fill('#in-timezone', 'America/New_York');
  await page.fill('#in-location', 'Room 5');
  await page.fill('#in-description', 'Budget\n1 + 1');
  await expect(page.locator('.cal-when')).toHaveText('Wednesday, 10 March 2027, 14:00 to 15:00 in America/New_York (UTC-05:00)', { timeout: 15000 });
  const outlook = 'path=/calendar/action/compose&rru=addevent&startdt=2027-03-10T19:00:00Z&enddt=2027-03-10T20:00:00Z&subject=Team%20meeting&body=Budget%3Cbr%3E1%20%2B%201&location=Room%205';
  for (const [name, href] of [
    ['Google Calendar', 'https://calendar.google.com/calendar/render?action=TEMPLATE&text=Team%20meeting&dates=20270310T190000Z/20270310T200000Z&details=Budget%0A1%20%2B%201&location=Room%205'],
    ['Outlook.com', `https://outlook.live.com/calendar/deeplink/compose?${outlook}`],
    ['Microsoft 365', `https://outlook.office.com/calendar/deeplink/compose?${outlook}`],
    ['Yahoo Calendar', 'https://calendar.yahoo.com/?v=60&TITLE=Team%20meeting&ST=20270310T190000Z&ET=20270310T200000Z&DESC=Budget%0A1%20%252B%201&in_loc=Room%205'],
  ]) {
    await expect(link(page, name)).toHaveAttribute('href', href);
    await expect(page.getByLabel(`${name} link`, { exact: true })).toHaveValue(href);
  }
  await expect(page.locator('.cal-notes')).toHaveCount(0);
});

test('calendar-link-generate: copy buttons and HTML', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(deep({ title: '<img src=x onerror=alert(1)> & "tea"', start: '2027-03-10T14:00', duration_minutes: '30', timezone: 'UTC' }));
  await expect(link(page, 'Google')).toBeVisible({ timeout: 15000 });
  const pasted = () => page.evaluate(() => navigator.clipboard.readText());
  await page.getByLabel('Copy Google Calendar link').click();
  await expect.poll(pasted).toBe(
    'https://calendar.google.com/calendar/render?action=TEMPLATE&text=%3Cimg%20src%3Dx%20onerror%3Dalert%281%29%3E%20%26%20%22tea%22&dates=20270310T140000Z/20270310T143000Z',
  );
  await page.getByRole('button', { name: 'Copy all links' }).click();
  await expect.poll(async () => (await pasted()).split('\n').map((l) => l.split(': ')[0])).toEqual(['Google Calendar', 'Outlook.com', 'Microsoft 365', 'Yahoo Calendar']);
  await page.getByRole('button', { name: 'Copy HTML' }).click();
  await expect.poll(pasted).toMatch(/^Add to calendar: <a href="https:/);
  // The HTML works: four links with the same addresses.
  const hrefs = await page.evaluate(async () => {
    const doc = new DOMParser().parseFromString(await navigator.clipboard.readText(), 'text/html');
    return [...doc.querySelectorAll('a')].map((a) => a.getAttribute('href'));
  });
  expect(hrefs).toEqual(await page.locator(`${out} a`).evaluateAll((all) => all.map((a) => a.getAttribute('href'))));
  await expect(page.locator(`${out} img`)).toHaveCount(0);
});

test('calendar-link-generate: all day switches the pickers', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-title', 'Conference');
  await page.fill('#in-start', '2027-12-30T11:30');
  await page.check('#in-all_day');
  await expect(page.locator('#in-start')).toHaveAttribute('type', 'date');
  await expect(page.locator('#in-start')).toHaveValue('2027-12-30');
  await expect(page.locator('#in-timezone')).toBeDisabled();
  await expect(link(page, 'Yahoo')).toHaveAttribute('href', /&ST=20271230&DUR=allday$/, { timeout: 15000 });
  // The npm package calendar-link 2.12.0 gives 20271230/20280102 for these three days.
  await page.fill('#in-end', '2028-01-01');
  await expect(link(page, 'Google')).toHaveAttribute('href', /&dates=20271230\/20280102$/);
  await expect(link(page, 'Outlook')).toHaveAttribute('href', /&startdt=2027-12-30&enddt=2028-01-02&allday=true&/);
  await expect(page.locator('.cal-notes')).toContainText('The last day, 2028-01-01, is included');
  await page.uncheck('#in-all_day');
  await expect(page.locator('#in-start')).toHaveValue('2027-12-30T11:30');
  await expect(page.locator('#in-timezone')).toBeEnabled();
});

test('calendar-link-generate: deep links the pickers cannot show', async ({ page }) => {
  await page.goto(deep({ title: 'Call', start: '2027-03-10T19:00:00Z', end: '2027-03-10T20:00:00Z', timezone: 'America/New_York' }));
  await expect(page.locator('#in-start')).toHaveValue('2027-03-10T19:00:00Z');
  await expect(page.locator('.cal-when')).toContainText('14:00 to 15:00 in America/New_York', { timeout: 15000 });
  await page.goto(deep({ title: 'Call', start: '2027-03-10 2:00 PM', end: '15:30', timezone: 'UTC' }));
  await expect(page.locator('.cal-when')).toContainText('14:00 to 15:30 UTC', { timeout: 15000 });
  await page.goto(deep({ title: 'Trip', start: '2027-03-10', end: '2027-03-12' }));
  await expect(page.locator('#in-all_day')).toBeChecked();
  await expect(page.locator('.cal-when')).toContainText('all day (3 days)', { timeout: 15000 });
  // The example address printed on the page, which fills every field.
  const example = (await page.locator('pre').allTextContents()).join('\n').match(/\/tools\/calendar-link-generate\/\?\S+/)![0];
  await page.goto(example);
  await expect(page.locator('.cal-when')).toHaveText('Wednesday, 10 March 2027 to Friday, 12 March 2027, all day (3 days)', { timeout: 15000 });
  await page.goto(deep({ title: 'Call', start: '03/04/2027 14:00', timezone: 'UTC' }));
  await expect(page.locator(out)).toContainText('could be 2027-04-03 or 2027-03-04', { timeout: 15000 });
});

test('calendar-link-generate: errors, notes and recovery', async ({ page }) => {
  await page.goto(deep({ title: 'T', start: '2027-03-10T14:00', timezone: 'America/New_York' }));
  const result = page.locator(out);
  await expect(result).toContainText('lasts 60 minutes', { timeout: 15000 });
  for (const [field, value, message] of [
    ['timezone', 'EST', 'America/New_York'],
    ['timezone', '', 'timezone is missing'],
    ['end', '2027-03-10T13:00', 'is before start'],
    ['duration_minutes', '527041', 'from 1 to 527040'],
    ['start', '2027-03-14T02:30', 'does not exist in America/New_York'],
    ['description', 'x'.repeat(8000), 'Shorten the description'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
    await input.fill(before);
    await expect(link(page, 'Google')).toBeVisible();
    await expect(result).not.toHaveClass(/error/);
  }
  await page.fill('#in-start', '2027-11-07T01:30');
  await expect(result).toContainText('happens twice');
  await page.fill('#in-timezone', 'floating');
  await expect(link(page, 'Yahoo')).toHaveAttribute('href', /&ST=20271107T013000&ET=20271107T023000$/);
});

test('calendar-link-generate: examples and Reset', async ({ page }) => {
  await page.goto(url);
  for (const [label, when] of [
    ['Three-day conference', 'Wednesday, 19 May 2027 to Friday, 21 May 2027, all day (3 days)'],
    ['Online meeting', 'Wednesday, 10 March 2027, 14:00 to 15:00 in America/New_York (UTC-05:00)'],
    ['Party past midnight', 'Friday, 31 December 2027, 21:00 to Saturday, 1 January 2028, 02:00 in Europe/London (UTC+00:00)'],
    ['Three-day conference', 'Wednesday, 19 May 2027 to Friday, 21 May 2027, all day (3 days)'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(page.locator('.cal-when')).toHaveText(when, { timeout: 15000 });
  }
  await page.click('#tool-reset');
  await expect(page.locator(out)).toHaveText('');
  await expect(page.locator('#in-start')).toHaveAttribute('type', 'datetime-local');
  await expect(page.locator('#in-timezone')).toBeEnabled();
});
