import { test, expect } from './fixtures';

const url = '/tools/macro-calculator/';
const out = '#tool-output';

// 2,000 kcal at 40/30/30: 200 g, 150 g and 67 g (Healthline, "How to count macros")
test('macro-calculator: percentages', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('#in-weight')).toBeHidden();
  await expect(page.locator('#in-alcohol')).toBeHidden();
  await expect(page.locator('.tool-cli-code code').first()).toHaveText('gizza tool macro-calculator calories=2000 carbs=40% protein=30% fat=30%');
  await page.fill('#in-calories', '2,000');
  await page.fill('#in-carbs', '40');
  await page.fill('#in-protein', '30%');
  await page.fill('#in-fat', '30%');
  await expect(page.locator('#tool-output .macro-answer')).toHaveText('2,000 kcal a day: 200 g carbohydrate, 150 g protein and 66.67 g fat', { timeout: 15000 });
  const text = (await page.locator(out).textContent()) ?? '';
  expect(text.trim().split('\n').slice(2, 13)).toEqual([
    'Per day:',
    'Carbohydrate: 200 g = 800 kcal (40%)',
    'Protein: 150 g = 600 kcal (30%)',
    'Fat: 66.67 g = 600 kcal (30%)',
    'Total: 2,000 kcal (8,368 kJ)',
    '',
    'Per meal (3 equal meals):',
    'Carbohydrate: 66.67 g',
    'Protein: 50 g',
    'Fat: 22.22 g',
    'Total: 666.67 kcal',
  ]);
  await expect(page.locator(out)).toContainText('Carbohydrate is 40% of the calories, below the range for adults of 45 to 65%.');
});

test('macro-calculator: body weight, and hidden fields do not count', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-calories', '2500');
  await page.fill('#in-carbs', '40%');
  await page.selectOption('#in-mode', 'body-weight');
  await expect(page.locator('#in-carbs')).toBeHidden();
  await expect(page.locator('label[for="in-protein"]')).toHaveText('Protein (2 g/kg or 0.9 g/lb)');
  await page.fill('#in-weight', '80 kg');
  await page.fill('#in-protein', '2 g/kg');
  await page.fill('#in-fat', '25%');
  await expect(page.locator('#tool-output .macro-answer')).toHaveText('2,500 kcal a day: 308.75 g carbohydrate, 160 g protein and 69.44 g fat', { timeout: 15000 });
});

test('macro-calculator: link for grams', async ({ page }) => {
  await page.goto(`${url}?mode=grams&carbs=200&protein=150&fat=70`);
  await expect(page.locator('#tool-output .macro-answer')).toHaveText('200 g carbohydrate, 150 g protein and 70 g fat give 2,030 kcal: 39.41% carbohydrate, 29.56% protein and 31.03% fat', { timeout: 15000 });
  await expect(page.locator('#in-calories')).toBeHidden();
  await expect(page.locator('#in-alcohol')).toBeVisible();
});

test('macro-calculator: errors say what to change', async ({ page }) => {
  await page.goto(url);
  const body = page.locator('body');
  await page.fill('#in-calories', '2000');
  await page.fill('#in-carbs', '40/30/30');
  await expect(body).toContainText('Carbohydrate: "40/30/30" has more than one number. The order of a ratio such as 40/30/30 is not fixed', { timeout: 15000 });
  await page.fill('#in-carbs', '50');
  await page.fill('#in-protein', '30');
  await page.fill('#in-fat', '30');
  await expect(body).toContainText('The percentages add up to 110%, not 100%.');
  await page.fill('#in-fat', '20');
  await page.fill('#in-meals', '3 meals');
  await expect(body).toContainText('Meals: "3 meals" is not a whole number from 1 to 12');
});
