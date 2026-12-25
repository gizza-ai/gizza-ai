import { test, expect } from './fixtures';

const url = '/tools/meeting-cost-calc/';
const out = '#tool-output';

// 8 people x $60 x 1 h = $480; x 52 = $24,960.
test('meeting-cost-calc: exact result, field by field', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-frequency')).toHaveValue('once');
  await expect(page.locator('#in-overhead')).toHaveValue('0');
  await expect(page.locator('#in-hours_per_year')).toHaveValue('2080');
  await page.fill('#in-attendees', '8');
  await expect(result).toContainText('Still needed: rate', { timeout: 15000 });
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-rate', '$60/hour');
  await expect(result).toContainText('Still needed: duration');
  await page.fill('#in-duration', '1 h');
  await expect(result).toContainText('Cost per meeting: $480.00');
  await page.selectOption('#in-frequency', 'weekly');
  await expect(result).toContainText('Cost per year');
  expect(await result.textContent()).toBe(
    'Cost per meeting: $480.00\nCost per year: $24,960.00 for 52 meetings\nCost per minute: $8.00\nAverage per person: $60.00\nWorking time: 8 person-hours, 416 per year\n\n' +
      'How the $480.00 is made up:\n- Time in the meeting: $480.00 for 1 h\n- Overhead: none added\n\nAttendees:\n- 8 people at $60.00 per hour: $480.00\n\n' +
      'Notes:\n- 52 meetings per year leaves out no holidays or vacation. If some are skipped, set meetings_per_year.',
  );
});

// calculate.co.nz: 8 people at 95,000 with 15% on-costs, weekly: 420 per meeting, 21,850 a year.
test('meeting-cost-calc: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ attendees: '8', rate: '$95,000/year', duration: '60 min', overhead: '15', frequency: 'weekly' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Cost per meeting: $420.19', { timeout: 15000 });
  await expect(result).toContainText('Cost per year: $21,850.00 for 52 meetings');
});

// $480 times the meetings in a year.
test('meeting-cost-calc: every frequency', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ attendees: '8', rate: '60', duration: '1 h' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Cost per meeting: 480.00', { timeout: 15000 });
  await expect(result).not.toContainText('per year');
  for (const [frequency, cost] of [
    ['every_workday', '124,800.00 for 260 meetings'],
    ['weekly', '24,960.00 for 52 meetings'],
    ['every_2_weeks', '12,480.00 for 26 meetings'],
    ['monthly', '5,760.00 for 12 meetings'],
    ['quarterly', '1,920.00 for 4 meetings'],
  ]) {
    await page.selectOption('#in-frequency', frequency);
    await expect(result).toContainText(`Cost per year: ${cost}`);
  }
  await page.fill('#in-meetings_per_year', '46');
  await expect(result).toContainText('Cost per year: 22,080.00 for 46 meetings');
  await expect(result).toContainText('meetings_per_year was used instead of frequency');
});

// fellow.ai: $200,000, $100,000 and $50,000 for one hour: around $168.
test('meeting-cost-calc: several groups', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-attendees', '1');
  await page.fill('#in-rate', '$200,000/year');
  await page.fill('#in-other_attendees', 'Manager: 1 x $100,000/year\n1 associate at $50k/year');
  await page.fill('#in-duration', '1 h');
  const result = page.locator(out);
  await expect(result).toContainText('Cost per meeting: $168.27', { timeout: 15000 });
  await expect(result).toContainText('- 1 person at $200,000.00 per year ($96.15 per hour): $96.15');
});

test('meeting-cost-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ attendees: '8', rate: '$60', duration: '90' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Cost per meeting: $720.00', { timeout: 15000 });
  await expect(result).toContainText('90 was read as minutes');
  for (const [field, value, message] of [
    ['rate', '120000', 'per hour, day, month or year'],
    ['rate', '$1.500', 'could be 1500 or 1.500'],
    ['duration', '2', 'could be minutes or hours'],
    ['overhead', '1.4', 'could be 1.4% or 40%'],
    ['other_attendees', '60 x 2', 'the other way round'],
    ['hours_per_year', '40', 'enter 2080'],
    ['attendees', '100001', 'from 1 to 100000'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
    await input.fill(before);
    await expect(result).toContainText('Cost per meeting: $720.00');
  }
});

// Workshop, by hand: 10 x 45 + 2 x 104,000 / 2,080 + 150 = 700 per hour, x 3.5 h + 250 = 2,700.
test('meeting-cost-calc: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Weekly team meeting', 'Cost per year: $24,960.00'],
    ['Daily stand-up on salaries', 'Cost per year: $28,000.00'],
    ['Workshop with managers and a room', 'Cost per meeting: €2,700.00'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
