import { test, expect } from './fixtures';

const url = '/tools/ev-charging-cost/';
const out = '#tool-output';

// calculator.academy, EV charging cost and time, example 1: 75 kWh from 20% to 80% at 90% is
// 45 kWh in the battery and 50 kWh billed: $8.50 at $0.17, $14.17 for a full charge, and
// 6.7568 hours at 7.4 kW.
test('ev-charging-cost: exact result, field by field', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-start')).toHaveValue('20');
  await expect(page.locator('#in-target')).toHaveValue('80');
  await expect(page.locator('#in-charging_efficiency')).toHaveValue('90');
  await expect(page.locator('#in-consumption_unit')).toHaveValue('mi_per_kwh');
  await expect(page.locator('#in-consumption_includes_losses')).not.toBeChecked();
  await page.fill('#in-battery', '75');
  await expect(result).toContainText('Electricity: 50 kWh from the charger, 45 kWh into the battery', { timeout: 15000 });
  await expect(result).toContainText('Enter a price to see the cost');
  await page.fill('#in-price', '$0.17');
  await page.fill('#in-charger_power', '7.4');
  await page.fill('#in-consumption', '3');
  await expect(result).toContainText('Added range');
  expect(await result.textContent()).toBe(
    'Cost: $8.50\nAdded range: 135 mi (217 km)\nCharging time: 6 h 45 min at 7.4 kW\nElectricity: 50 kWh from the charger, 45 kWh into the battery\n\n' +
      '- Battery: 20% to 80% of 75 kWh\n- Charging losses: 5 kWh (90% of the electricity reaches the battery)\n- Consumption: 3 mi/kWh (33.33 kWh/100 mi, 20.71 kWh/100 km)\n' +
      '- Price: $0.17 per kWh\n- Cost of driving: $6.30 per 100 miles, $3.91 per 100 km\n- From empty to full (0% to 100%): $14.17\n' +
      '- Power: 7.4 kW, if the car accepts that much\n- Each hour of charging adds 20 mi (32.2 km)',
  );
  // 50 kWh at 3 miles per kWh.
  await page.check('#in-consumption_includes_losses');
  await expect(result).toContainText('Added range: 150 mi');
  await page.uncheck('#in-consumption_includes_losses');
  await expect(result).toContainText('Added range: 135 mi');
});

// zecar.com/calculator/charging: 60 kWh from 20% to 80% at 35c is 36 x 0.35 = 12.60 before losses.
test('ev-charging-cost: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ battery: '60 kWh', start: '20%', target: '80%', price: '35c', charging_efficiency: '100', charger_power: '22', car_max_power: '11' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Cost: 12.60', { timeout: 15000 });
  await expect(result).toContainText('Charging time: 3 h 16 min at 11 kW');
  await expect(result).toContainText('35c was read as 0.35 of the main unit');
});

// 45 kWh in the battery and 50 kWh from the charger: added range by the definition of each unit.
test('ev-charging-cost: every consumption unit', async ({ page }) => {
  await page.goto(`${url}?battery=75`);
  const result = page.locator(out);
  for (const [unit, value, range] of [
    ['mi_per_kwh', '4', '180 mi (290 km)'],
    ['km_per_kwh', '6', '270 km (168 mi)'],
    ['kwh_per_100mi', '30', '150 mi (241 km)'],
    ['kwh_per_100km', '18', '250 km (155 mi)'],
    ['wh_per_mi', '300', '150 mi (241 km)'],
    ['wh_per_km', '180', '250 km (155 mi)'],
    ['mpge', '101.1', '150 mi (241 km)'],
    ['full_range_mi', '300', '180 mi (290 km)'],
    ['full_range_km', '500', '300 km (186 mi)'],
  ]) {
    await page.selectOption('#in-consumption_unit', unit);
    await page.fill('#in-consumption', value);
    await expect(result).toContainText(`Added range: ${range}`, { timeout: 15000 });
  }
});

test('ev-charging-cost: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ battery: '75', price: '€0,17' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Cost: €8.50', { timeout: 15000 });
  await expect(result).toContainText('0,17 was read as 0.17, with a decimal comma');
  for (const [field, value, message] of [
    ['price', '17', 'could be pence or cents'],
    ['price', '1,500', 'could be 1500 or 1.500'],
    ['start', '0.2', 'could be 0.2% or 20%'],
    ['target', '20', 'must be below target'],
    ['battery', '75 kW', 'is a power'],
    ['battery', '1001', 'from 0.1 to 1000 kWh'],
    ['charger_power', '32 A', 'volts and amps'],
    ['charging_efficiency', '10', 'for losses of 10%, enter 90%'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await input.fill(before);
    await expect(result).toContainText('Cost: €8.50');
  }
});

test('ev-charging-cost: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Overnight at home', 'Cost: $8.50'],
    ['Fast charger with a fee', 'Cost: €35.19'],
    ['UK night rate to 100%', 'Cost: £3.27'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
