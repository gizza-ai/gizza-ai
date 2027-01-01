import { test, expect, fillLarge } from './fixtures';

const url = '/tools/plus-code/';
const out = '#tool-output';

// 8FVC9G8F+6W, its center and its short codes: Open Location Code specification, "Short Codes".
test('plus-code: coordinates to code and back', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toBeEmpty();
  await page.fill('#in-location', '47.3656, 8.5248');
  await expect(result).toContainText('Plus Code: 8FVC9G8F+6W', { timeout: 15000 });
  expect((await result.textContent())?.trim()).toBe(`Plus Code: 8FVC9G8F+6W
Center: 47.3655625, 8.5248125

South-west corner: 47.3655, 8.52475
North-east corner: 47.365625, 8.524875
Cell size: about 13.9 m north-south, 9.42 m east-west (10 digits)

Coordinates read as: 47.3656° N, 8.5248° E
Map: https://plus.codes/8FVC9G8F+6W`);
  // The same coordinates in minutes and seconds.
  await page.fill('#in-location', '47°21\'56.0"N 8°31\'29.3"E');
  await expect(result).toContainText('Coordinates read as: 47.3655555556° N');
  await expect(result).toContainText('Plus Code: 8FVC9G8F+6W');
  await page.fill('#in-location', '8fvc9g8f+6w');
  await expect(result).toContainText('Center: 47.3655625, 8.5248125\nPlus Code: 8FVC9G8F+6W');
  await expect(result).not.toContainText('Coordinates read as');
});

// Expected codes: test_data/encoding.csv of github.com/google/open-location-code.
test('plus-code: every length', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [location, digits, code] of [
    ['40.615,173.901', '2', '8V000000+'],
    ['0.5,-179.5', '4', '62G20000+'],
    ['20.375,2.775', '6', '7FG49Q00+'],
    ['-41,-7', '8', '4CFM2222+'],
    ['47.0000625,8.0000625', '10', '8FVC2222+22'],
    ['20.3701125,2.782234375', '11', '7FG49QCJ+2VX'],
    ['30.760710361,5.623188694', '12', '8F27QJ6F+77PC'],
    ['20.3701135,2.78223535156', '13', '7FG49QCJ+2VXGJ'],
    ['66,-15', '14', '9CR72222+222222'],
    ['51.089925,72.339482', '15', '9J3J38QQ+XQH3452'],
  ]) {
    await page.selectOption('#in-digits', digits);
    await page.fill('#in-location', location);
    await expect(result).toContainText(`Plus Code: ${code}\n`, { timeout: 15000 });
    await expect(result).toContainText(`(${digits} digits)`);
  }
});

test('plus-code: short codes and links with parameters', async ({ page }) => {
  await page.goto(`${url}?location=9G8F%2B6W&reference=47.339563%2C8.556687`);
  const result = page.locator(out);
  await expect(result).toContainText('Plus Code: 8FVC9G8F+6W', { timeout: 15000 });
  await expect(result).toContainText('It is the right one if the reference point is within 0.5°');
  // An unescaped + in a link arrives as a space.
  await page.goto(`${url}?location=8FVC9G8F+6W&reference=47.373313,8.537562`);
  await expect(result).toContainText('was read as 8FVC9G8F+6W', { timeout: 15000 });
  await expect(result).toContainText('Short code: 9G8F+6W');
  await expect(result).toContainText('Short code: 8F+6W');
  await page.fill('#in-reference', '');
  await page.fill('#in-location', '9G8F+6W Zürich');
  await expect(result).toContainText('a reference point is needed');
  await expect(result).toHaveClass(/error/);
});

test('plus-code: poles, 180 degrees and wrong input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [location, text] of [
    // CFX2X2X2+X2, 62G22222+22: encoding.csv and the Python reference.
    ['90, 0', 'Plus Code: CFX2X2X2+X2'],
    ['0, 180', 'Plus Code: 62G22222+22'],
    ['0, -180', 'Plus Code: 62G22222+22'],
    ['-122.4194, 37.7749', 'the longitude is first'],
    ['91, 0', 'outside -90 to 90'],
    ['51,5074,-0,1278', 'has 4 coordinates'],
    ['8FVC9G8F6W', 'write 8FVC9G8F+6W'],
    ['8FVC9G8F +6W', 'space next to the plus sign'],
    ['8FVCO000+', "contains 'O'"],
    ['8FVC9G8F+6', 'only one character after the +'],
    ['Zürich', 'Place names and addresses are not looked up'],
  ]) {
    await page.fill('#in-location', location);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('plus-code: examples, reset and length limit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Eiffel Tower to code', 'Plus Code: 8FW4V75V+8Q'],
    ['Code to coordinates', 'Center: 47.3655625, 8.5248125'],
    ['Short code near Zürich', 'Plus Code: 8FVC9G8F+6W'],
    ['Make short codes', 'Short code: 8F+6W'],
    ['Degrees, minutes, seconds, 11 digits', 'Plus Code: 4RRH46V8+74M'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.click('#tool-reset');
  await expect(page.locator('#in-location')).toHaveValue('');
  await expect(result).toBeEmpty();
  await fillLarge(page, '#in-location', `8FVC9G8F+6W ${'é'.repeat(188)}`);
  await expect(result).toContainText('Plus Code: 8FVC9G8F+6W', { timeout: 15000 });
  await fillLarge(page, '#in-location', `8FVC9G8F+6W ${'é'.repeat(189)}`);
  await expect(result).toContainText('at most 200 characters');
});
