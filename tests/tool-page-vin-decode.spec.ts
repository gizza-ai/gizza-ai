import { test, expect, fillLarge } from './fixtures';

const out = '#tool-output';

// Expected values: NHTSA vPIC for this VIN (2003 Honda, passenger car, check digit correct); builder: Wikibooks WMI list (1HG).
test('vin-decode page decodes a US car exactly', async ({ page }) => {
  await page.goto('/tools/vin-decode/');
  await page.fill('#in-vin', 'vin: 1hgcm826 33a-004352');
  await expect(page.locator(out)).toContainText('Model year: 2003', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(0, 13)).toEqual([
    'VIN: 1HGCM82633A004352',
    'Model year: 2003',
    'Country: United States (North America)',
    'Make: Honda',
    'Manufacturer: Honda Development & Manufacturing of America, LLC (formerly Honda of America Mfg., Ohio)',
    'Vehicle type: Passenger car',
    'Check digit: VALID (3)',
    '',
    'Manufacturer code (1-3): 1HG',
    'Vehicle details (4-9): CM8263',
    'Vehicle identifier (10-17): 3A004352',
    'Plant code (11): A',
    'Serial number: 004352',
  ]);
});

// Published as a genuine VIN that fails the North American check (Wikipedia, "Vehicle identification number").
test('vin-decode deep link: European VIN without a check digit', async ({ page }) => {
  await page.goto('/tools/vin-decode/?vin=WP0ZZZ99ZTS392124');
  await expect(page.locator(out)).toContainText('Check digit: DOES NOT MATCH (found Z, expected', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Model year: 1996 or 2026 (unconfirmed)');
  await expect(page.locator(out)).toContainText('Country: Germany (Europe)');
  await expect(page.locator(out)).toContainText('Make: Porsche');
});

test('vin-decode example chip: heavy truck shows both years', async ({ page }) => {
  await page.goto('/tools/vin-decode/');
  await page.getByRole('button', { name: 'Heavy truck, two possible years' }).click();
  await expect(page.locator(out)).toContainText('Model year: 1986 or 2016', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Make: Kenworth');
});

// Audi built the A3 type 8V from 2012 to 2020, so 1989 must not be given as the year.
test('vin-decode does not date a European Audi by the US rule', async ({ page }) => {
  await page.goto('/tools/vin-decode/?vin=WAUZZZ8V6KA000001');
  await expect(page.locator(out)).toContainText('Model year: 2019 or 1989', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Check digit: VALID (6)');
});

// NHTSA vPIC: 1C4RJFAG is a Jeep Grand Cherokee, model year 2015.
test('vin-decode shows one make for a shared Chrysler code, and takes a "VIN number" label', async ({ page }) => {
  await page.goto('/tools/vin-decode/');
  await page.fill('#in-vin', 'VIN number 1C4RJFAG8FC000001');
  await expect(page.locator(out)).toContainText('Model year: 2015 (likely)', { timeout: 15000 });
  expect((await page.locator(out).textContent()) ?? '').toContain('\nMake: Jeep\n');
});

test('vin-decode explains bad input', async ({ page }) => {
  await page.goto('/tools/vin-decode/');
  const vin = page.locator('#in-vin');
  const body = page.locator('body');
  await vin.fill('1HGCM82633A00435');
  await expect(body).toContainText('exactly 17 characters, but this has 16', { timeout: 15000 });
  await vin.fill('1HGCM82633AOO4352');
  await expect(body).toContainText('try 1HGCM82633A004352 (its check digit is correct)');
  await vin.fill('1HGCM82633A0é4352');
  await expect(body).toContainText("Character 13 is 'é'");
  await fillLarge(page, '#in-vin', 'A'.repeat(200_000));
  await expect(body).toContainText('longer than 100 characters');
});
