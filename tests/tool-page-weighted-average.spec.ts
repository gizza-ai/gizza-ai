import { test, expect, fillLarge } from './fixtures';

const url = '/tools/weighted-average/';
const out = '#tool-output';

// rapidtables.com weighted average example 1: 90 at 20%, 75 at 30%, 82 at 50% gives 81.5.
test('weighted-average: exact text', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-data', 'Homework, 90, 20%\nMidterm, 75, 30%\n82, 50%');
  await expect(result).toContainText('Weighted average: 81.5', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'Weighted average: 81.5\nTotal weight: 100%\nSimple average, all weights equal: 82.3333\n\n' +
      'Calculation: (90 × 20% + 75 × 30% + 82 × 50%) ÷ 100% = 81.5 ÷ 100% = 81.5\n\nItems:\n' +
      'Homework: value 90, weight 20% (20% of the total), adds 18\n' +
      'Midterm: value 75, weight 30% (30% of the total), adds 22.5\n' +
      '3: value 82, weight 50% (50% of the total), adds 41',
  );
});

// omnicalculator.com: 191.92 / 10 = $19.19.
test('weighted-average: deep link with every parameter', async ({ page }) => {
  const data = encodeURIComponent('5 $19.99\n3 $13.99\n2 $25.00');
  await page.goto(`${url}?data=${data}&order=weight-first&comma=separator&decimals=2`);
  await expect(page.locator(out)).toContainText('= $191.92 ÷ 10 ≈ $19.19', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Weighted average: $19.19 (rounded)');
});

test('weighted-average: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?data=' }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Weighted average: ', { timeout: 15000 });
});

// rapidtables.com 81.5, inchcalculator.com 3.48, omnicalculator.com $19.19;
// 8 × 0.6 + 3 × 0.3 + 1 × 0.1 = 5.8 by hand.
test('weighted-average: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, average] of [
    ['Course grade', 'Weighted average: 81.5'],
    ['Grade points by credits', 'Weighted average: 3.48 (rounded)'],
    ['Average purchase price', 'Weighted average: $19.19 (rounded)'],
    ['Portfolio return', 'Weighted average: 5.8%'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(average, { timeout: 15000 });
  }
});

test('weighted-average: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['1,500', 'could be the number 1500 without a weight, or the two numbers 1 and 500'],
    ['90,30\n80,70', '"90,30" is the two numbers 90 and 30'],
    ['1,500 30\n2,500 10', 'Weighted average: 1750'],
    ['90,5\t30\n80\t70', 'Weighted average: 83.15'],
    ['30% 90\n70% 80', 'Set order to value-first or weight-first'],
    ['Exam 1 90\nExam 2 80', 'could be the item "Exam 1" with 90 and no weight'],
    ['90 80\n0.3 0.7', 'the first line has the values and the second the weights'],
    ['90% 1\n0.9 1', 'do not all have the same unit'],
    ['(5) 30', 'can also mean a negative number'],
  ]) {
    await page.fill('#in-data', input);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
});

test('weighted-average: each setting', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-data', '30% 90\n70% 80');
  await page.selectOption('#in-order', 'weight-first');
  await expect(result).toContainText('Weighted average: 83\n', { timeout: 15000, useInnerText: false });
  await page.selectOption('#in-order', 'value-first');
  await expect(result).toContainText('Weighted average: 48.8235%');
  await page.selectOption('#in-order', 'auto');
  await page.fill('#in-data', '1,500 30\n2,500 10');
  for (const [comma, text] of [
    ['decimal', 'Weighted average: 1.75'],
    ['thousands', 'Weighted average: 1750'],
    ['separator', 'has 3 numbers'],
    ['auto', 'Weighted average: 1750'],
  ]) {
    await page.selectOption('#in-comma', comma);
    await expect(result).toContainText(text);
  }
  await page.fill('#in-data', '1 1; 2 2');
  for (const [decimals, text] of [
    ['', 'Weighted average: 1.6667 (rounded)'],
    ['0', 'Weighted average: 2 (rounded)'],
    ['15', 'Weighted average: 1.666666666666667 (rounded)'],
    ['16', 'whole number from 0 to 15'],
    ['-1', 'whole number from 0 to 15'],
    ['2.5', 'whole number from 0 to 15'],
  ]) {
    await page.fill('#in-decimals', decimals);
    await expect(result).toContainText(text);
  }
});

// Expected values computed with Python fractions.Fraction: 82, 83, and 63/70 = 90%.
test('weighted-average: no item is dropped or guessed', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['HW 90 30 Quiz 70 10\nExam 80 60', 'Line 1: "HW 90 30 Quiz 70 10" has 4 numbers'],
    ['HW 90 30; Quiz 70 10\nExam 80 60', 'Weighted average: 82'],
    ['Homework 90 30% Midterm 75 20% Final 82 50%', 'has 6 numbers'],
    ['Homework 90 30%; Midterm 75 20%; Final 82 50%', 'Weighted average: 83'],
    ['Name, Score, Max\nQuiz, 18, 20\nExam, 45, 50', 'The column "Max" looks like the highest possible score'],
    ['Quiz, 90%, 20\nExam, 90%, 50', 'Weighted average: 90%'],
    ['1e-400 1; 1 1', '"1e-400" has an exponent outside -30 to 30'],
    ['A 90', '"A 90" has only one number. Every item needs a value and a weight'],
    ['| Item | Score | Weight |\n|---|---|---|\n| HW | 90 | 30 |\n| Exam | 80 | 70 |', 'Weighted average: 83'],
  ]) {
    await page.fill('#in-data', input);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await fillLarge(page, '#in-data', '1,'.repeat(250000));
  await expect(result).toContainText('has more than 1000 columns or words', { timeout: 20000 });
});

test('weighted-average: errors and limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['90', 'has only one number'],
    ['Quiz 90 30\nExam 80', 'Line 2: "Exam 80" has only one number'],
    ['90 0', 'All weights are 0'],
    ['A, B+, 3', 'is a letter grade'],
    ['héllo 😀', 'has no numbers'],
  ]) {
    await page.fill('#in-data', input);
    await expect(result).toContainText(message, { timeout: 15000 });
  }
  await fillLarge(page, '#in-data', '90 1\n80 1\n'.repeat(5000));
  await expect(result).toContainText('Only the first 100 of 10000 items are listed', { timeout: 20000 });
  await expect(result).toContainText('Weighted average: 85');
  await fillLarge(page, '#in-data', '90 1\n'.repeat(10001));
  await expect(result).toContainText('more than 10000 items', { timeout: 20000 });
  await fillLarge(page, '#in-data', '9'.repeat(500001));
  await expect(result).toContainText('longer than 500000 characters', { timeout: 20000 });
});
