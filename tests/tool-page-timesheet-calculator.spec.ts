import { test, expect } from './fixtures';

const sampleLog = [
  '9:00-12:30 Acme kickoff call',
  '13:00-17:15 Acme build feature',
  '2024-01-15 10:00-11:00 #Beta review',
].join('\n');

test('timesheet-calculator page totals projects and billable amount', async ({ page }) => {
  await page.goto('/tools/timesheet-calculator/');
  await page.fill('#in-log', sampleLog);
  await page.fill('#in-rate', '100');
  await page.fill('#in-currency', '$');
  await page.selectOption('#in-round', '0');

  const out = page.locator('#tool-output');
  await expect(out).toContainText('"project": "Acme"', { timeout: 15000 });
  await expect(out).toContainText('"minutes": 465');
  await expect(out).toContainText('"project": "Beta"');
  await expect(out).toContainText('"total_hours": 8.75');
  await expect(out).toContainText('"total_amount": 875');
  await expect(out).toContainText('3 entries across 2 project(s) · 8.75 h · $875.00');
});

test('timesheet-calculator query-param deep-link prefills and computes rounding', async ({ page }) => {
  await page.goto(
    '/tools/timesheet-calculator/?log=' +
      encodeURIComponent('9:00-9:04 Smith intake call') +
      '&rate=300&round=6&currency=' +
      encodeURIComponent('$'),
  );

  await expect(page.locator('#in-log')).toHaveValue('9:00-9:04 Smith intake call', {
    timeout: 15000,
  });
  await expect(page.locator('#in-rate')).toHaveValue('300');
  await expect(page.locator('#in-round')).toHaveValue('6');
  await expect(page.locator('#tool-output')).toContainText('"minutes": 6', { timeout: 15000 });
  await expect(page.locator('#tool-output')).toContainText('"total_amount": 30');
});

test('timesheet-calculator bills short entries without cent drift and rejects 9-5', async ({ page }) => {
  await page.goto('/tools/timesheet-calculator/');
  const out = page.locator('#tool-output');

  // 3 x 20 minutes is one hour: $100.00, not $99.99.
  await page.fill('#in-log', '9:00-9:20 Acme\n10:00-10:20 Acme\n11:00-11:20 Acme');
  await page.fill('#in-rate', '100');
  await expect(out).toContainText('3 entries across 1 project(s) · 1.00 h · $100.00', { timeout: 15000 });

  // 1pm to 5pm is 4 hours.
  await page.fill('#in-log', '1-5pm Acme');
  await expect(out).toContainText('1 entry across 1 project(s) · 4.00 h · $400.00');

  await page.fill('#in-log', '9-5 Acme');
  await expect(out).toContainText('ambiguous');
  await expect(out).toContainText('09:00-17:00');
});
