import { test, expect } from './fixtures';

const url = '/tools/ffmi-calculator/';
const out = '#tool-output';

// 90 kg, 190 cm, 12%: the JavaScript of triagemethod.com/ffmi-calculator, run with Node,
// gives 79.2 kg lean, FFMI 21.9391 and normalized 21.3091.
test('ffmi-calculator: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-weight', '90 kg');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-height', '190 cm');
  await expect(page.locator(out)).toContainText('Formulas for women', { timeout: 15000 });
  await page.fill('#in-body_fat', '12');
  await expect(page.locator(out)).toContainText('FFMI: 21.94');
  expect(((await page.locator(out).textContent()) ?? '').split('\n\n').slice(0, 3)).toEqual([
    [
      'FFMI: 21.94 kg/m²',
      'Normalized FFMI: 21.31 kg/m² (for a height of 1.80 m, with the factor 6.3)',
      'Lean body mass: 79.20 kg',
      'Fat mass: 10.80 kg',
    ].join('\n'),
    [
      'If the body-fat figure is 3 points off:',
      '9% body fat: FFMI 22.69, normalized 22.06',
      '15% body fat: FFMI 21.19, normalized 20.56',
    ].join('\n'),
    [
      'Read as: weight 90 kg, height 190 cm, body fat 12%.',
      'Lean mass = 90 × (1 − 12 ÷ 100) = 79.2 kg',
      'FFMI = 79.2 ÷ 1.9² = 21.9391',
      'Normalized = 21.9391 + 6.3 × (1.8 − 1.9) = 21.3091',
    ].join('\n'),
  ]);
  await expect(page.locator(out)).toContainText('one sample of 157 male athletes');
});

// Same source: 176 lb, 71 in, 15% gives 67.8574 kg, 20.8648 and 20.8433.
test('ffmi-calculator: deep link in lb and feet', async ({ page }) => {
  const query = new URLSearchParams({ weight: '176 lb', height: '5\'11"', body_fat: '15%' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('FFMI: 20.86 kg/m²', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Normalized FFMI: 20.84');
  await expect(page.locator(out)).toContainText('Lean body mass: 149.60 lb (67.86 kg)');
});

// calculator.net: 80 kg, 180 cm, male gives 61.4, 62.7 and 57.8 kg.
test('ffmi-calculator: estimates without body fat', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-weight', '80 kg');
  await page.fill('#in-height', '180 cm');
  await page.selectOption('#in-sex', 'male');
  const result = page.locator(out);
  await expect(result).toContainText('Boer (1984): 61.42 kg', { timeout: 15000 });
  await expect(result).not.toContainText('women');
  await expect(result).toContainText('James (1976): 62.72 kg');
  await expect(result).toContainText('Hume (1966): 57.79 kg');
  await expect(result).toContainText('there is no FFMI here');
  await page.fill('#in-weight', '150 kg');
  await expect(result).toContainText('James (1976): no value. Above a BMI of 42.97');
});

test('ffmi-calculator: the example for the terminal and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool ffmi-calculator "80 kg" \'height=180 cm\'');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('FFMI: 20.99', { timeout: 15000 });
});

test('ffmi-calculator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text, missing] of [
    ['135 lb, 5 ft 4 in, 24%', 'no limit for women', 'Boer'],
    ['Man, no body-fat figure', 'Boer (1984): 61.42 kg', 'Fat mass'],
    ['80 kg, 180 cm, 15%', 'FFMI: 20.99 kg/m²', 'women'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(out)).not.toContainText(missing);
  }
});

test('ffmi-calculator: unclear input is refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ weight: '80 kg', height: '180 cm', body_fat: '15' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('FFMI: 20.99', { timeout: 15000 });
  for (const [field, value, text] of [
    ['weight', '80', 'Write 80 kg or 80 lb'],
    ['weight', '12 st 8 lb', 'One stone is 14 lb'],
    ['weight', '9'.repeat(101), 'at most 100 characters'],
    ['height', '180', 'write 180 cm'],
    ['height', '5.11 ft', 'Write 5 ft 11 in, or 5 ft 1.32 in'],
    ['body_fat', '0.15', 'write 15%'],
    ['body_fat', '12-18%', 'could be a range'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
    await input.fill(before);
    await expect(result).toContainText('FFMI: 20.99');
  }
  await page.fill('#in-weight', '80,0 kg');
  await expect(result).toContainText('"80,0" was read as 80.');
});

test('ffmi-calculator: fits a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  try {
    await page.goto(`${url}?${new URLSearchParams({ weight: '176 lb', height: '5 ft 11 in', sex: 'female' })}`);
    await expect(page.locator(out)).toContainText('Hume (1966)', { timeout: 15000 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
  } finally {
    await page.setViewportSize({ width: 1280, height: 720 });
  }
});
