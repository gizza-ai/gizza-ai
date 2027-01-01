import { test, expect, fillLarge } from './fixtures';

const url = '/tools/electricity-cost/';
const out = '#tool-output';

// 1500 W x 3 h = 4.5 kWh; x $0.17 = $0.765 a day, x 365 = $279.225 a year, / 12 = $23.27.
test('electricity-cost: exact result, field by field', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-quantity')).toHaveValue('1');
  await page.fill('#in-power', '1500 W');
  await expect(result).toContainText('Still needed: hours_per_day', { timeout: 15000 });
  await page.fill('#in-hours_per_day', '3 h');
  await page.fill('#in-price', '$0.17');
  await expect(result).toContainText('Cost per day');
  expect(await result.textContent()).toBe(
    'Cost per day: $0.765\nCost per month: $23.27\nCost per year: $279.23\n' +
      'Electricity: 4.5 kWh per day, 136.88 kWh per month, 1,642.5 kWh per year\n\n' +
      '- Appliance: 1,500 W for 3 h, every day\n- Cost per hour switched on: $0.255\n- Price: $0.17 per kWh\n' +
      '- A year is 365 days, and a month is a twelfth of that (30.42 days)',
  );
  await page.fill('#in-quantity', '2');
  await expect(result).toContainText('Cost per year: $558.45');
  await page.fill('#in-duty_cycle', '50%');
  await expect(result).toContainText('Cost per year: $279.23');
});

// US Department of Energy example: 200 W x 4 h x 120 days = 96 kWh x 8.5 cents = $8.16 a year.
test('electricity-cost: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ power: '200 W', hours_per_day: '4 h', price: '8.5 cents', days_of_use: '120/year' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Cost per year: 8.16', { timeout: 15000 });
  await expect(result).toContainText('96 kWh per year');
  await expect(result).toContainText('8.5 cents was read as 0.085 of the main unit');
});

// "White" and "Whirlpool" contain "wh", and kWh/1000 h is watts: none may invent 24 hours.
// EPREL lists a lamp of 4.00 W as 4 kWh/1000h.
test('electricity-cost: watts need the hours, a kWh label does not', async ({ page }) => {
  await page.goto(`${url}?price=0.2`);
  const result = page.locator(out);
  for (const power of ['White lamp: 60 W', 'Whirlpool washer: 500 W', '4 kWh/1000h']) {
    await page.fill('#in-power', power);
    await page.fill('#in-hours_per_day', '');
    await expect(result).toHaveText('Still needed: hours_per_day (the time in use on one day, such as 3 h or 45 min).', { timeout: 15000 });
    await page.fill('#in-hours_per_day', '10 h');
    await expect(result).toContainText('for 10 h, every day');
  }
  // 0.004 kW x 10 h x 0.2.
  await expect(result).toContainText('Cost per day: 0.008\n');
  await page.fill('#in-hours_per_day', '');
  await page.fill('#in-power', 'Whirlpool fridge: 300 kWh/year');
  await expect(result).toContainText('Cost per year: 60.00');
});

// 0.1 kW x 5 h x 15 ct = 7.5 cents, as the FAQ on the page says.
// Eurostat nrg_pc_204: Poland 1.0640 zl in 2024-S2; x 0.5 kWh x 365 = 194.18.
test('electricity-cost: small amounts and prices with three decimals', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ power: '100 W', hours_per_day: '5 h', price: '$0.15' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Cost per day: $0.075\n', { timeout: 15000 });
  await expect(result).toContainText('Cost per hour switched on: $0.015\n');
  await page.fill('#in-price', '1.064 zł');
  await expect(result).toContainText('Cost per year: 194.18 zł');
  await page.fill('#in-price', '28 P');
  await expect(result).toContainText('Cost per day: £0.14\n');
  await page.fill('#in-price', '1000001');
  await expect(result).toContainText('price must be from 0 to 1000000 per kWh, not 1000001.');
});

test('electricity-cost: list of appliances', async ({ page }) => {
  await page.goto(`${url}?price=0.30`);
  const result = page.locator(out);
  await page.fill('#in-more_appliances', 'Fridge: 150 W, 24 h, 1/3\nLamps: 10 W, 5 h, x6\nFreezer: 200 kWh/year');
  // 438 + 109.5 + 200 = 747.5 kWh.
  await expect(result).toContainText('Cost per year: 224.25', { timeout: 15000 });
  await expect(result).toContainText('- Fridge: 10.95 per month, 131.40 per year (58.6%)');
  await expect(result).toContainText('- 6 x Lamps: 2.74 per month, 32.85 per year (14.6%)');
  await page.fill('#in-more_appliances', 'TV: 100, 5 h');
  await expect(result).toContainText('line 1: 100 has no unit');
  await page.fill('#in-more_appliances', 'Kettle: 2 kW, 5 min, 3/7');
  await expect(result).toContainText('Write 3/week for the first, or 42.857143% for the second');
  // The largest list: 200 x 0.5 kWh a day.
  await fillLarge(page, '#in-more_appliances', 'TV: 100 W, 5 h\n'.repeat(200));
  await expect(result).toContainText('Cost per day: 30.00');
  await fillLarge(page, '#in-more_appliances', 'TV: 100 W, 5 h\n'.repeat(201));
  await expect(result).toContainText('At most 200 appliances');
});

test('electricity-cost: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ power: '1,5 kW', hours_per_day: '3', price: '0.30' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Cost per day: 1.35', { timeout: 15000 });
  await expect(result).toContainText('1,5 was read as 1.5, with a decimal comma');
  for (const [field, value, message] of [
    ['price', '30', 'could be cents or pence'],
    ['price', '$30', 'write 30 ct or 30p'],
    ['power', '2', 'could be 2 W or 2 kW'],
    ['power', '2 kWh', 'without a period'],
    ['hours_per_day', '30', 'write 30 min'],
    ['days_of_use', '5', '5/week, 5/month or 5/year'],
    ['duty_cycle', '0.33', 'could be 0.33% or 33%'],
    ['quantity', '10001', 'from 1 to 10000'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await input.fill(before);
    await expect(result).toContainText('Cost per day: 1.35');
  }
  await page.fill('#in-hours_per_day', '24 h');
  await expect(result).toContainText('Set duty_cycle to the part of the time it runs');
});

test('electricity-cost: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Space heater', 'Cost per year: $91.80'], // 540 kWh
    ['Fridge that runs a third of the time', 'Cost per year: £122.64'], // 438 kWh
    ['Several appliances', 'By appliance:'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
