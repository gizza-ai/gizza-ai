import { test, expect } from './fixtures';

const url = '/tools/fuel-cost/';
const out = '#tool-output';

// inchcalculator.com/fuel-cost-calculator: 30 miles on 22 days at 25 mpg is 660 miles and
// 26.4 gallons; at $3.20 it is $84.48.
test('fuel-cost: exact result, starting with miles, mpg (US) and US gallons', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-distance_unit')).toHaveValue('mi');
  await expect(page.locator('#in-efficiency_unit')).toHaveValue('mpg_us');
  await expect(page.locator('#in-price_unit')).toHaveValue('us_gallon');
  await expect(page.locator('#in-round_trip')).not.toBeChecked();
  await page.fill('#in-distance', '30');
  await expect(result).toHaveText('');
  await page.fill('#in-efficiency', '25');
  await expect(result).toContainText('Enter a price to see the cost.', { timeout: 15000 });
  await page.fill('#in-price', '$3.20');
  await page.fill('#in-trips', '22');
  await expect(result).toContainText('Fuel cost: $84.48');
  expect(await result.textContent()).toBe(
    'Fuel cost: $84.48\nFuel used: 26.4 US gal (99.93 L, 21.98 UK gal)\n\n- Per trip: $3.84\n- Per mile: $0.1280, per km: $0.0795\n' +
      '- Price: $3.20 per US gallon ($0.8454 per litre)\n- Distance: 660 mi (1,062.17 km): 22 trips of 30 mi\n- Efficiency: 25 mpg (US) (30.02 mpg (UK), 9.41 L/100 km, 10.63 km/L)',
  );
  await page.check('#in-round_trip');
  await expect(result).toContainText('Fuel cost: $168.96');
  await page.uncheck('#in-round_trip');
  await expect(result).toContainText('Fuel cost: $84.48');
});

// omnicalculator.com/everyday-life/gas: 295 km at 8 L/100 km and 1.6 €/L is 23.6 L and
// €37.76, €9.44 for each of 4 people.
test('fuel-cost: deep link with typed units', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ distance: '295 km', efficiency: '8 L/100 km', price: '€1.6/L', people: '4' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Fuel cost: €37.76', { timeout: 15000 });
  await expect(result).toContainText('Per person: €9.44 (4 people)');
  await expect(result).toContainText('Fuel used: 23.6 L');
  await expect(result).toContainText('used km, as written with the number, instead of distance_unit mi');
});

// 100 miles each: mpg from the NIST factors, computed with Python fractions; the rest by definition.
test('fuel-cost: every unit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-distance', '100');
  for (const [unit, value, used] of [
    ['mpg_us', '25', '4 US gal (15.14 L'],
    ['mpg_uk', '25', '4 UK gal (18.18 L'],
    ['l_per_100km', '10', '16.09 L'],
    ['km_per_l', '10', '16.09 L'],
    ['gal_us_per_100mi', '4', '4 US gal (15.14 L'],
    ['kwh_per_100km', '10', '16.09 kWh'],
    ['kwh_per_100mi', '30', '30 kWh'],
    ['wh_per_km', '100', '16.09 kWh'],
    ['wh_per_mi', '300', '30 kWh'],
    ['km_per_kwh', '10', '16.09 kWh'],
    ['mi_per_kwh', '4', '25 kWh'],
    ['mpge', '100', '33.7 kWh'],
  ]) {
    await page.selectOption('#in-efficiency_unit', unit);
    await page.fill('#in-efficiency', value);
    await expect(result).toContainText(`used: ${used}`, { timeout: 15000 });
  }
  await page.selectOption('#in-efficiency_unit', 'l_per_100km');
  await page.selectOption('#in-distance_unit', 'km');
  await page.fill('#in-efficiency', '10');
  await page.fill('#in-price', '2');
  for (const [unit, cost] of [['litre', '20.00'], ['us_gallon', '5.28'], ['uk_gallon', '4.40']]) {
    await page.selectOption('#in-price_unit', unit);
    await expect(result).toContainText(`Fuel cost: ${cost}`);
  }
  await page.selectOption('#in-price_unit', 'kwh');
  await expect(result).toContainText('The price is per kWh');
});

test('fuel-cost: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ distance: '1,500', distance_unit: 'km', efficiency: '8', efficiency_unit: 'l_per_100km', price: '€1.50', price_unit: 'litre' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Fuel cost: €180.00', { timeout: 15000 });
  await expect(result).toContainText('1,500 was read as 1500, with a thousands comma');
  for (const [field, value, message] of [
    ['distance', '1.500', 'could be 1500 or 1.500'],
    ['distance', '1500 m', 'miles or metres'],
    ['efficiency', '30 mpg', 'US or UK miles per gallon'],
    ['efficiency', '25/32', 'two numbers'],
    ['price', '145.9', 'pence or cents'],
    ['price', '1,599', 'could be 1599 or 1.599'],
    ['people', '101', 'whole number from 1 to 100'],
    ['trips', '1001', 'whole number from 1 to 1000'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await input.fill(before);
    await expect(result).toContainText('Fuel cost: €180.00');
  }
});

test('fuel-cost: example chips give the results on the page', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['300 miles and back, 4 people', 'Per person: $17.50'],
    ['480 km in litres', 'Fuel cost: €59.40'],
    ['UK commute for a month', 'Fuel cost: £77.82'],
    ['Electric car', 'Charging cost: €10.80'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
