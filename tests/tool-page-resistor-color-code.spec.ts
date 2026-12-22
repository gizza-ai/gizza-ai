import { test, expect } from './fixtures';

const url = '/tools/resistor-color-code/';
const out = '#tool-output';
const picture = '.rcc-picture img';
const band = (n: number, job: string) => `Band ${n}: ${job}`;

test('resistor-color-code: deep link with bands', async ({ page }) => {
  // Wikipedia, "Electronic color code": 2.26 kΩ, 1%.
  await page.goto(`${url}?bands=red+red+blue+brown+brown`);
  await expect(page.locator(out)).toContainText('2.26 kΩ ±1%', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text).toContain('Resistance: 2260 ohms\nRange: 2.2374 kΩ to 2.2826 kΩ\n');
  expect(text).toContain('Standard value: yes, in E48, E96, E192');
  // The picker shows the same bands.
  await expect(page.getByLabel('5 bands', { exact: true })).toBeChecked();
  await expect(page.getByLabel(band(3, 'digit'))).toHaveValue('blue');
  await expect(page.getByLabel(band(5, 'tolerance'))).toHaveValue('brown');
});

test('resistor-color-code: deep link with a value', async ({ page }) => {
  // Omni Calculator: 10 kΩ with 5 bands is brown, black, black, red.
  await page.goto(`${url}?value=10k&band_count=5&tolerance=0.5`);
  await expect(page.locator(out)).toContainText('Bands (5): brown, black, black, red, green', { timeout: 15000 });
  await expect(page.getByLabel(band(4, 'multiplier'))).toHaveValue('red');
});

test('resistor-color-code: deep link with both', async ({ page }) => {
  // The example link on the page itself has to work.
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?bands=' }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('4.7 kΩ ±5%', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('The bands match the given value.');
  await page.goto(`${url}?bands=yellow+violet+red+gold&value=47k`);
  await expect(page.locator(out)).toContainText('is 4.7 kΩ ±5%, not 47 kΩ', { timeout: 15000 });
  // Typing the value again replaces the bands.
  await page.fill('#in-value', '47k0');
  await expect(page.locator(out)).toContainText('47 kΩ ±5%\nBands (4): yellow, violet, orange, gold');
});

test('resistor-color-code: picking colors', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator(out)).toBeHidden();
  await expect(page.locator(picture)).toBeHidden();
  await page.getByLabel(band(1, 'digit')).selectOption('yellow', { timeout: 15000 });
  await page.getByLabel(band(2, 'digit')).selectOption('violet');
  await page.getByLabel(band(3, 'multiplier')).selectOption('brown');
  await expect(page.locator(out)).toBeHidden();
  await page.getByLabel(band(4, 'tolerance')).selectOption('gold');
  // Wikipedia, "Electronic color code": 470 Ω, 5%.
  await expect(page.locator(out)).toContainText('470 Ω ±5%');
  await expect(page.locator('#in-bands')).toHaveValue('yellow violet brown gold');

  // Going to 5 bands keeps the colors by their job and waits for the third digit.
  await page.getByLabel('5 bands', { exact: true }).check();
  await expect(page.locator(out)).toBeHidden();
  await expect(page.getByLabel(band(4, 'multiplier'))).toHaveValue('brown');
  await page.getByLabel(band(3, 'digit')).selectOption('black');
  await expect(page.locator(out)).toContainText('4.7 kΩ ±5%');
  await page.getByLabel('6 bands', { exact: true }).check();
  await page.getByLabel(band(6, 'temperature coefficient')).selectOption('red');
  await expect(page.locator(out)).toContainText('4.7 kΩ ±5%, 50 ppm/K');
  await page.getByLabel('3 bands', { exact: true }).check();
  await expect(page.locator(out)).toContainText('470 Ω ±20%');

  await page.locator('#tool-reset').click();
  await expect(page.locator(out)).toBeHidden();
  await expect(page.locator(picture)).toBeHidden();
  await expect(page.getByLabel(band(1, 'digit'))).toHaveValue('');
});

test('resistor-color-code: the picture has the right colors', async ({ page }) => {
  await page.goto(`${url}?bands=yellow+violet+red+gold`);
  const image = page.locator(picture);
  await expect(image).toBeVisible({ timeout: 15000 });
  const seen = await image.evaluate(async (img: HTMLImageElement) => {
    await img.decode();
    const canvas = document.createElement('canvas');
    canvas.width = img.naturalWidth;
    canvas.height = img.naturalHeight;
    const ctx = canvas.getContext('2d')!;
    ctx.drawImage(img, 0, 0);
    const line = ctx.getImageData(0, 75, canvas.width, 1).data;
    const runs: string[] = [];
    for (let x = 8; x < canvas.width; x++) {
      const at = (i: number) => `${line[i * 4]},${line[i * 4 + 1]},${line[i * 4 + 2]}`;
      // Only areas of one color, not the blended edges.
      if (at(x) === at(x - 8) && runs[runs.length - 1] !== at(x)) runs.push(at(x));
    }
    return runs;
  });
  const body = '234,215,176';
  const lead = '154,163,173';
  expect(seen).toEqual([lead, body, '255,225,25', body, '142,36,170', body, '215,25,28', body, '201,162,39', body, lead]);
  await expect(page.locator('.rcc-picture a')).toHaveAttribute('href', /^data:image\/svg\+xml/);
});

test('resistor-color-code: value to bands, and the newest entry wins', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Bands for 220 Ω' }).click();
  await expect(page.locator(out)).toContainText('Bands (4): red, red, brown, gold', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('assumed: a tolerance of ±5%');
  await page.selectOption('#in-tolerance', '1');
  await expect(page.locator(out)).toContainText('Bands (5): red, red, black, black, brown');
  await page.selectOption('#in-tempco', '25');
  await expect(page.locator(out)).toContainText('Bands (6): red, red, black, black, brown, yellow');

  // Changing a color reads the bands again.
  await page.getByLabel(band(4, 'multiplier')).selectOption('orange');
  await expect(page.locator(out)).toContainText('220 kΩ ±1%, 25 ppm/K');
  await expect(page.locator('#in-value')).toHaveValue('');
  await expect(page.locator('#in-tolerance')).toHaveValue('auto');

  await page.fill('#in-value', '1M5');
  await expect(page.locator(out)).toContainText('Bands (4): brown, green, green, gold');
  await expect(page.locator('#in-bands')).toHaveValue('');
  await page.fill('#in-bands', 'RD RD OG GD');
  await expect(page.locator(out)).toContainText('22 kΩ ±5%');
  await expect(page.locator('#in-value')).toHaveValue('');

  await page.fill('#in-value', '0');
  await expect(page.locator(out)).toContainText('zero-ohm link');
  await expect(page.locator(picture)).toBeVisible();
});

test('resistor-color-code: unclear input is explained', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-bands', 'brown black black red brown');
  await expect(result).toContainText('Read from the other end, these bands mean 120 Ω ±1%', { timeout: 15000 });
  await page.fill('#in-bands', 'gold red violet yellow');
  await expect(result).toContainText('yellow, violet, red, gold is 4.7 kΩ ±5%');
  await expect(page.locator(picture)).toBeHidden();
  await page.fill('#in-bands', 'röd red red');
  await expect(result).toContainText('"röd" is not a band color');
  await page.fill('#in-bands', 'red '.repeat(51));
  await expect(result).toContainText('204 characters long; the limit is 200');
  await page.fill('#in-value', '4,700');
  await expect(result).toContainText('a comma can be a decimal point or a thousands separator');
  await page.fill('#in-value', '10m');
  await expect(result).toContainText('Write 10M for 10 megohms');
  await page.fill('#in-value', '4532');
  await expect(result).toContainText('The nearest E192 values are 4.53 kΩ and 4.59 kΩ.');
});
