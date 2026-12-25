import { test, expect } from './fixtures';

const url = '/tools/body-fat-calc/';
const out = '#tool-output';

// guyru.github.io/calculators/navy-body-fat-calculator.html, its JavaScript run with
// Node: 180/38/90 cm is 19.81%. The equation for inches, in Python 3, gives 19.9%.
test('body-fat-calc: exact result for a man', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-height', '180 cm');
  await page.fill('#in-neck', '38 cm');
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-waist', '90 cm');
  await page.fill('#in-weight', '80');
  await expect(page.locator(out)).toContainText('64.2 kg lean', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Estimated body fat: 19.8% (U.S. Navy circumference method, men).',
      'Typical error ±3.5 points: for about two of three people the real value is between 16.3% and 23.3%.',
      'ACE chart for men: average (18 to 24%).',
      'Of 80 kg: 15.8 kg fat and 64.2 kg lean mass.',
      '',
      'Read as: male, height 180 cm, neck 38 cm, waist 90 cm.',
      '495 ÷ (1.0324 − 0.19077 × log10(90 − 38) + 0.15456 × log10(180)) − 450 = 19.8%',
      'The published equation for inches gives 19.9%.',
    ].join('\n'),
  );
});

// Same source: 165/32/70/95 cm is 24.86%.
test('body-fat-calc: women need the hip', async ({ page }) => {
  await page.goto(url);
  await page.selectOption('#in-sex', 'female');
  await page.fill('#in-height', '165');
  await page.fill('#in-neck', '32');
  await page.fill('#in-waist', '70');
  await expect(page.locator(out)).toContainText('Missing: hip', { timeout: 15000 });
  await expect(page.locator(out)).toHaveClass(/error/);
  await page.fill('#in-hip', '95');
  await expect(page.locator(out)).toContainText('body fat: 24.9%');
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

// Navy "Guide 4", January 2016, table 3: height 70 in, circumference value 60 in is 32%.
test('body-fat-calc: deep link in inches', async ({ page }) => {
  const query = new URLSearchParams({ sex: 'female', units: 'imperial', height: '5\'10"', neck: '13', waist: '32', hip: '41' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('log10(32 + 41 − 13)', { timeout: 15000 });
  const percent = /body fat: ([\d.]+)%/.exec((await page.locator(out).textContent()) ?? '')?.[1];
  expect(Math.round(Number(percent))).toBe(32);
});

test('body-fat-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool body-fat-calc');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('body fat: 19.8%', { timeout: 15000 });
});

// Expected values: Python 3 with the published equations.
test('body-fat-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text, missing] of [
    ['Woman, 5 ft 4 in', 'body fat: 28.6%', 'kg'],
    ['Man, 5 ft 10 in', 'body fat: 17.5%', 'hip'],
    ['Woman, 165 cm', 'body fat: 24.9%', 'mass'],
    ['Man, 180 cm', 'body fat: 19.8%', 'hip'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(out)).not.toContainText(missing);
  }
});

test('body-fat-calc: unclear input is refused or named', async ({ page }) => {
  await page.goto(`${url}?height=180&neck=38&waist=90`);
  const result = page.locator(out);
  await expect(result).toContainText('19.8%', { timeout: 15000 });
  for (const [field, value, text] of [
    ['height', '70', 'write 70 in'],
    ['height', '5.11 ft', 'write 5 ft 11 in, or 5 ft 1.3 in'],
    ['height', '1.80', 'write 1.80 m'],
    ['neck', '15', 'write 15 in'],
    ['neck', '38-39', 'range'],
    ['neck', '95', 'outside the possible 24 to 70 cm'],
    ['waist', '35', 'write 35 in'],
    ['neck', '69', 'outside the 2 to 70%'],
    ['waist', '38 cm', 'write 38 in'],
    ['waist', '50', 'outside the 2 to 70%'],
    ['waist', 'é', 'not a unit'],
    ['weight', '12 st', '1 stone is 14 lb'],
    ['weight', '9'.repeat(101), 'at most 100 characters'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).toHaveClass(/error/);
    await input.fill(before);
    await expect(result).toContainText('19.8%');
  }
  await page.fill('#in-neck', '60');
  await page.fill('#in-waist', '50');
  await expect(result).toContainText('The waist (50 cm) must be larger than the neck (60 cm)');
  await page.fill('#in-waist', '90');
  await page.fill('#in-neck', '38,0');
  await expect(result).toContainText('38,0 was read as 38, with a decimal comma');
  await page.fill('#in-hip', '98');
  await expect(result).toContainText('The hip was not used');
});

test('body-fat-calc: fits a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  try {
    await page.goto(`${url}?height=180&neck=38&waist=90&weight=80`);
    await expect(page.locator(out)).toContainText('19.8%', { timeout: 15000 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
    await expect(page.locator('label[for="in-height"]')).toHaveCSS('text-transform', 'none');
  } finally {
    await page.setViewportSize({ width: 1280, height: 720 });
  }
});
