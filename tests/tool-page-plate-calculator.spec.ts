import { test, expect, fillLarge } from './fixtures';

const url = '/tools/plate-calculator/';
const out = '#tool-output';
const plates = '#plates-drawing .plates-plate';

// (100 - 20 - 5) / 2 = 37.5. 100 kg / 0.45359237 = 220.46 lb.
test('plate-calculator: exact text with collars', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-target', '100 kg');
  await page.fill('#in-bar', '20 kg');
  await page.fill('#in-collars', '2.5 kg');
  const result = page.locator(out);
  await expect(result).toContainText('25 + 10 + 2.5 kg', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'Each side: 25 + 10 + 2.5 kg',
      'Total: 100 kg (220.46 lb)',
      '',
      'Bar 20 kg + 2 collars of 2.5 kg + 2 × 37.5 kg of plates',
      'Plates to choose from: any number of 25, 20, 15, 10, 5, 2.5 and 1.25 kg',
    ].join('\n'),
  );
  await expect(page.locator(plates)).toHaveText(['25', '10', '2.5']);
});

test('plate-calculator: nearest weights below and above', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-target', '101 kg');
  const result = page.locator(out);
  await expect(result).toContainText('cannot be loaded exactly', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      '101 kg cannot be loaded exactly with these plates.',
      '',
      'Nearest below: 100 kg (220.46 lb), 1 kg less',
      'Each side: 25 + 15 kg',
      '',
      'Nearest above: 102.5 kg (225.97 lb), 1.5 kg more',
      'Each side: 25 + 15 + 1.25 kg',
      '',
      'Bar 20 kg (standard, as none was given)',
      'Plates to choose from: any number of 25, 20, 15, 10, 5, 2.5 and 1.25 kg',
    ].join('\n'),
  );
  await expect(page.locator('#plates-drawing .plates-caption')).toHaveText(['One side for 100 kg', 'One side for 102.5 kg']);
});

test('plate-calculator: deep link with all fields for a target', async ({ page }) => {
  await page.goto(`${url}?target=${encodeURIComponent('60 kg')}&bar=${encodeURIComponent('20 kg')}&collars=0&plates=${encodeURIComponent('1x15, 2x10 kg')}`);
  const result = page.locator(out);
  await expect(result).toContainText('Each side: 10 + 10 kg', { timeout: 15000 });
  await expect(result).toContainText('1 pair of 15 and 2 pairs of 10 kg');
  await expect(page.locator('#in-plates')).toHaveValue('1x15, 2x10 kg');
});

test('plate-calculator: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['100 kg', 'Each side: 25 + 15 kg'],
    ['225 lb', 'Each side: 45 + 45 lb'],
    ['95 kg with a few plates at home', 'Nearest below: 92.5 kg'],
    ['Add up 45 + 25 + 10 lb per side', 'Total: 205 lb (92.99 kg)'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('plate-calculator: 225 on a kg bar is asked about, and Reset clears the drawing', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-target', '225');
  await page.fill('#in-bar', '20 kg');
  const result = page.locator(out);
  await expect(result).toContainText('Write 225 kg or 225 lb.', { timeout: 15000 });
  await expect(result).toHaveClass(/error/);
  await expect(page.locator(plates)).toHaveCount(0);
  await page.fill('#in-target', '225 lb');
  await expect(result).toContainText('Nearest above: 225.97 lb (102.5 kg), 0.97 lb more');
  await expect(result).not.toHaveClass(/error/);
  await expect(page.locator(plates)).toHaveCount(5);
  await page.click('#tool-reset');
  await expect(page.locator(plates)).toHaveCount(0);
});

test('plate-calculator: two plates, and target with loaded', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-target', 'two plates');
  const result = page.locator(out);
  await expect(result).toContainText('"two plates" was read as 100 kg', { timeout: 15000 });
  await page.fill('#in-loaded', '2x20, 1x10 kg');
  await expect(result).toContainText('Fill in target or loaded, not both.');
  await page.fill('#in-target', '');
  await expect(result).toContainText('Total: 120 kg (264.55 lb)');
});

test('plate-calculator: too long a list is refused', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-target', '100 kg');
  await fillLarge(page, '#in-plates', '20, '.repeat(20000));
  await expect(page.locator(out)).toContainText('longer than 500 characters', { timeout: 15000 });
});

test('plate-calculator: the example link on the page works', async ({ page }) => {
  await page.goto(`${url}?target=100%20kg&loaded=none&bar=20%20kg&collars=2.5%20kg&plates=25%2C%2020%2C%2010%2C%205%2C%202.5%20kg`);
  await expect(page.locator(out)).toContainText('Each side: 25 + 10 + 2.5 kg', { timeout: 15000 });
});

test('plate-calculator: lb plates on a kg bar', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-loaded', '45 lb');
  await page.fill('#in-bar', '20 kg');
  // 20 kg = 44.09 lb, and 2 x 45 lb.
  await expect(page.locator(out)).toContainText('Total: 134.09 lb (60.82 kg)', { timeout: 15000 });
  await expect(page.locator(plates)).toHaveText(['45']);
});
