import { test, expect } from './fixtures';

const url = '/tools/feels-like-temperature/';
const out = '#tool-output';

// 90 °F with 70%: 105.9 °F with the NWS algorithm.
test('feels-like-temperature: heat index and humidex', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-temperature', '90 °F');
  await page.fill('#in-humidity', '70%');
  await expect(page.locator(out)).toContainText('105.9', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Heat index 105.9 °F (41.1 °C), humidex 45.8 (114.4 on the °F scale)',
      '',
      'Heat index: 105.9 °F (41.1 °C), NWS category: Danger',
      'Humidex: 45.8 (114.4 on the °F scale), degree of comfort: Dangerous; possible heat stroke',
      'Wind chill: not defined. Reason: it needs an air temperature of 50 °F (10 °C) or below.',
      'Dew point: 78.9 °F (26.1 °C)',
      'Relative humidity: 70%',
      '',
      'Formulas:',
      'Heat index: US National Weather Service (Rothfusz regression, SR 90-23, with its adjustments for dry and humid air)',
      'Humidex: Environment Canada (Masterton and Richardson 1979)',
      'Dew point: Magnus formula, 17.625 and 243.04 °C (Alduchov and Eskridge 1996)',
      '',
      'How the input was read:',
      'temperature: 90 °F  →  90 °F (32.2 °C)',
      'humidity: 70%  →  70%',
    ].join('\n'),
  );
});

// -20 °C with 30 km/h: -32.6 °C; 0 °F with 15 mph: -19.4 °F.
test('feels-like-temperature: wind chill from a link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ temperature: '-20 °C', wind: '30 km/h' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Wind chill -32.6 °C (-26.6 °F)', { timeout: 15000 });
  await expect(result).toContainText('Environment Canada: High risk');
  await page.fill('#in-temperature', '0 F');
  await page.fill('#in-wind', '15 mph');
  await expect(result).toContainText('Wind chill -19.4 °F (-28.6 °C)', { timeout: 15000 });
});

test('feels-like-temperature: dew point example', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'From the dew point' }).click();
  await expect(page.locator(out)).toContainText('Humidex: 34.0, degree of comfort: Some discomfort', { timeout: 15000 });
});

test('feels-like-temperature: unclear input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-temperature', '30');
  await page.fill('#in-humidity', '60%');
  await expect(result).toContainText('temperature: 30 has no unit. Write 30 °C for Celsius or 30 °F', { timeout: 15000 });
  await page.fill('#in-temperature', '30 C');
  await page.fill('#in-humidity', '0.7');
  await expect(result).toContainText('0.7 can mean 0.7% or 70%', { timeout: 15000 });
  await page.fill('#in-humidity', '');
  await page.fill('#in-dew_point', '31 C');
  await expect(result).toContainText('is above the air temperature', { timeout: 15000 });
});

// The link that the page itself shows as an example. 30 °C with a dew point of 15 °C is 40%.
test('feels-like-temperature: humidity and dew point together', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ temperature: '90 °F', humidity: '70%', dew_point: '79 °F', wind: '15 mph' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Humidity and dew point agree within rounding', { timeout: 15000 });
  await page.fill('#in-temperature', '30 C');
  await page.fill('#in-humidity', '60%');
  await page.fill('#in-dew_point', '15 C');
  await expect(result).toContainText('means 40.2% humidity, not 60%', { timeout: 15000 });
});
